//! Reading the repository: the function catalogues, the match map, claims, waves,
//! the try folders, the level table and the progress report.

use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const EXPECTED_SHA1: &str = "aa91b1c3b9b1a244320c47580b77342ef9856e95";
const LIBGCC_START: u32 = 0x12_EE30;
const LIBGCC_END: u32 = 0x13_1A00;

#[derive(Clone)]
pub struct FnRow {
    pub name: String,
    pub addr: u32,
    pub size: u32,
    pub area: String,
    pub cls: String,
    pub levels: String,
    pub status: String,
    pub closeness: f64,
    pub src: String,
    pub defined: bool,
    pub claim: String,
    pub best: String,
    pub runs: usize,
    pub asm: bool,
}

#[derive(Clone)]
pub struct Wave {
    pub name: String,
    pub budget: usize,
    pub queue: bool,
    pub near: bool,
    pub functions: Vec<String>,
    pub exact: usize,
    pub tried: usize,
    pub claims: usize,
}

#[derive(Clone)]
pub struct Measure {
    pub name: String,
    pub matched_functions: u64,
    pub total_functions: u64,
    pub matched_code: u64,
    pub total_code: u64,
    pub code_percent: f64,
    pub fuzzy: f64,
}

#[derive(Clone)]
pub struct Report {
    pub overall: Measure,
    pub categories: Vec<Measure>,
}

fn rows(path: &Path) -> Vec<Vec<String>> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(|s| s.to_string()).collect())
        .collect()
}

fn hex(s: &str) -> u32 {
    u32::from_str_radix(s, 16).unwrap_or(0)
}

fn num(s: &str) -> u64 {
    s.replace(',', "").parse().unwrap_or(0)
}

pub fn libm_addrs(root: &Path) -> Vec<u32> {
    rows(&root.join("config").join("libm.tsv"))
        .iter()
        .filter_map(|r| r.get(2).map(|a| hex(a)))
        .collect()
}

pub fn level_titles(root: &Path, version: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for r in rows(&root.join("config").join(version).join("levels.tsv")) {
        if r.len() >= 3 {
            out.insert(r[0].clone(), r[2].clone());
        }
    }
    out
}

/// The level directory names the extractor writes, as levels.tsv spells them.
pub fn level_dirs(root: &Path, version: &str) -> Vec<String> {
    rows(&root.join("config").join(version).join("levels.tsv"))
        .iter()
        .filter_map(|r| r.get(1).map(|d| d.clone()))
        .collect()
}

/// The source file a new definition of this function goes in, as tools/layout.py does.
pub fn src_path(name: &str, area: &str, addr: u32) -> String {
    if let Some(l) = name.strip_prefix("func_L") {
        let nn = &l[..2];
        let addr_part = &l[3..];
        if area == "shared" {
            format!("src/overlays/shared/L{nn}_{addr_part}.c")
        } else {
            format!("src/overlays/{area}/L{nn}_{addr_part}.c")
        }
    } else {
        format!("src/{area}/{addr:08X}.c")
    }
}

pub fn area_of(addr: u32, seg: &str, cls: &str, levels: &str, libm: &[u32]) -> String {
    if cls == "level" {
        let first = levels.split(',').next().unwrap_or("L00");
        let dir = first.split('_').nth(1).unwrap_or("level");
        return format!("l{}_{dir}", &first[1..]);
    }
    if cls == "common" {
        return "shared".to_string();
    }
    if addr >= LIBGCC_START && addr < LIBGCC_END {
        return "libgcc".to_string();
    }
    if libm.contains(&addr) {
        return "libm".to_string();
    }
    match seg {
        "core_text" => "core".to_string(),
        "net_text" => "net".to_string(),
        _ => "game".to_string(),
    }
}

/// Every function: the executable's list plus the level overlay list (a shared overlay
/// function appears once), merged with the match map, src/, claims and try runs.
pub fn scan(root: &Path, version: &str) -> Vec<FnRow> {
    let libm = libm_addrs(root);
    let mut by_name: HashMap<String, FnRow> = HashMap::new();

    for r in rows(&root.join("config").join("functions.tsv")) {
        if r.len() < 4 {
            continue;
        }
        let area = area_of(hex(&r[1]), &r[3], "", "", &libm);
        by_name.insert(
            r[0].clone(),
            FnRow {
                name: r[0].clone(),
                addr: hex(&r[1]),
                size: hex(&r[2]),
                area,
                cls: String::new(),
                levels: String::new(),
                status: String::new(),
                closeness: 0.0,
                src: String::new(),
                defined: false,
                claim: String::new(),
                best: String::new(),
                runs: 0,
                asm: false,
            },
        );
    }
    for r in rows(&root.join("config").join("overlay_functions.tsv")) {
        if r.len() < 5 {
            continue;
        }
        // class `main`: an overlay function identical to a resident one, matched under
        // its resident name; listing it twice would count the function twice.
        if r[3] == "main" {
            continue;
        }
        let area = area_of(hex(&r[1]), "text", &r[3], &r[4], &libm);
        by_name.insert(
            r[0].clone(),
            FnRow {
                name: r[0].clone(),
                addr: hex(&r[1]),
                size: hex(&r[2]),
                area,
                cls: r[3].clone(),
                levels: r[4].clone(),
                status: String::new(),
                closeness: 0.0,
                src: String::new(),
                defined: false,
                claim: String::new(),
                best: String::new(),
                runs: 0,
                asm: false,
            },
        );
    }

    // the match map: status, closeness, source file
    for r in rows(&root.join("config").join(version).join("map.tsv")) {
        if r.len() < 6 {
            continue;
        }
        if let Some(row) = by_name.get_mut(&r[0]) {
            row.status = r[2].clone();
            row.src = r[1].clone();
            row.closeness = r[5].parse().unwrap_or(0.0);
            row.defined = r[2] == "match";
        }
    }

    // src/ definitions, so the tool sees what is in the tree even when map.tsv is stale
    for p in walk_c(&root.join("src")) {
        if let Ok(text) = std::fs::read_to_string(&p) {
            for name in definitions(&text) {
                if let Some(row) = by_name.get_mut(&name) {
                    row.defined = true;
                    row.src = p
                        .strip_prefix(root)
                        .unwrap_or(&p)
                        .display()
                        .to_string()
                        .replace('\\', "/");
                    if row.status.is_empty() {
                        row.status = "match".to_string();
                    }
                }
            }
        }
    }

    // claims
    let claims = root.join("build").join("claims");
    if let Ok(rd) = std::fs::read_dir(&claims) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("func_") {
                continue;
            }
            let owner = std::fs::read_to_string(e.path())
                .ok()
                .and_then(|t| t.split_whitespace().next().map(|s| s.to_string()))
                .unwrap_or_default();
            if let Some(row) = by_name.get_mut(&name) {
                row.claim = owner;
            }
        }
    }

    // try folders: best logged verdict, runs used, assembly present
    let try_dir = root.join("build").join("try");
    if let Ok(rd) = std::fs::read_dir(&try_dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("func_") {
                continue;
            }
            let (best, runs) = best_logged(&e.path());
            if let Some(row) = by_name.get_mut(&name) {
                row.best = best;
                row.runs = runs;
            }
        }
    }

    // assembly present (setup_asm.sh has run for this function's segment)
    let asm_root = root.join("asm");
    for row in by_name.values_mut() {
        row.asm = asm_exists(&asm_root, row);
    }

    let mut out: Vec<FnRow> = by_name.into_values().collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn asm_exists(asm_root: &Path, row: &FnRow) -> bool {
    if row.cls == "level" || row.cls == "common" {
        let level = row.levels.split(',').next().unwrap_or("");
        asm_root.join("overlays").join(level).join("nonmatchings").join(format!("{}.s", row.name)).is_file()
    } else {
        // splat writes one directory per segment under asm/nonmatchings
        std::fs::read_dir(asm_root.join("nonmatchings"))
            .ok()
            .map(|rd| {
                rd.flatten().any(|e| {
                    e.file_name().to_string_lossy().starts_with("func_")
                        && e.path().join(format!("{}.s", row.name)).is_file()
                })
            })
            .unwrap_or(false)
    }
}

pub fn best_logged(work: &Path) -> (String, usize) {
    let Ok(text) = std::fs::read_to_string(work.join("runs.log")) else {
        return (String::new(), 0);
    };
    let mut best = String::new();
    let mut best_diff = u64::MAX;
    let mut runs = 0;
    for line in text.lines() {
        let mut parts = line.splitn(2, ' ');
        let cand = parts.next().unwrap_or("");
        let verdict = parts.next().unwrap_or("");
        if cand.is_empty() || verdict.is_empty() {
            continue;
        }
        runs += 1;
        if verdict == "EXACT" {
            best = "EXACT".to_string();
            best_diff = 0;
            continue;
        }
        if let Some(rest) = verdict.strip_prefix("BYTES ") {
            let n = rest.split('/').next().unwrap_or("0").parse().unwrap_or(u64::MAX);
            if best != "EXACT" && n < best_diff {
                best_diff = n;
                best = verdict.to_string();
            }
            continue;
        }
        // keep the first non-numeric verdict (COMPILE / SIZE) when nothing is closer yet
        if best.is_empty() {
            best = verdict.to_string();
        }
    }
    (best, runs)
}

/// Every function a C file defines, the way tools/layout.py recognises them:
/// `func_XXXXXXXX`, `func_LNN_XXXXXXXX`, `func_FB_XXXXXXXX`, with a PAL suffix.
fn definitions(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("extern") || t.starts_with("static inline") || t.starts_with('#') {
            continue;
        }
        let i = match t.find("func_") {
            Some(i) => i,
            None => continue,
        };
        let rest = &t[i..];
        let name: String = rest.chars().take_while(|c| *c != '(').collect();
        if !name.ends_with(')') {
            continue;
        }
        let name = name.trim_end_matches(')');
        if is_func_name(name) && !t.ends_with(';') {
            out.push(name.to_string());
        }
    }
    out
}

fn is_func_name(s: &str) -> bool {
    let core = s.strip_suffix("__pal").unwrap_or(s);
    let after = match core.strip_prefix("func_") {
        Some(a) => a,
        None => return false,
    };
    let hex_part = match after.strip_prefix("L") {
        // LNN_XXXXXXXX
        Some(a) if a.len() == 11 && a.as_bytes()[0..2].iter().all(|c| c.is_ascii_digit()) && a.as_bytes()[2] == b'_' => &a[3..],
        _ => return false,
    };
    // allow the FB_ prefix too
    let hex_part = match hex_part.strip_prefix("FB_") {
        Some(h) => h,
        None if hex_part.len() == 8 => hex_part,
        None => return false,
    };
    hex_part.len() == 8 && hex_part.chars().all(|c| c.is_ascii_hexdigit())
}

fn walk_c(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "c") {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

pub fn waves(root: &Path) -> Vec<Wave> {
    let dir = root.join("build").join("waves");
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Ok(v) = serde_json::from_str::<Value>(&std::fs::read_to_string(&p).unwrap_or_default()) {
                    let name = v["name"].as_str().unwrap_or("").to_string();
                    let functions: Vec<String> = v["functions"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                        .unwrap_or_default();
                    let mut exact = 0;
                    let mut tried = 0;
                    for f in &functions {
                        let (best, runs) = best_logged(&root.join("build").join("try").join(f));
                        if best == "EXACT" {
                            exact += 1;
                        }
                        if runs > 0 {
                            tried += 1;
                        }
                    }
                    let claims = std::fs::read_dir(dir.join(format!("{name}.claims")))
                        .map(|rd| rd.flatten().count())
                        .unwrap_or(0);
                    out.push(Wave {
                        name,
                        budget: v["budget"].as_u64().unwrap_or(0) as usize,
                        queue: v["queue"].as_bool().unwrap_or(false),
                        near: v["near"].as_bool().unwrap_or(false),
                        functions,
                        exact,
                        tried,
                        claims,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    out
}

pub fn parse_report(path: &Path) -> Option<Report> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    // report.json mixes numbers (matched_functions) and comma strings (matched_code);
    // accept either.
    let jnum = |v: &Value, key: &str| -> u64 {
        match &v[key] {
            Value::Number(n) => n.as_u64().unwrap_or(0),
            Value::String(s) => num(s),
            _ => 0,
        }
    };
    let measure = |v: &Value, name: String| Measure {
        name,
        matched_functions: jnum(v, "matched_functions"),
        total_functions: jnum(v, "total_functions"),
        matched_code: jnum(v, "matched_code"),
        total_code: jnum(v, "total_code"),
        code_percent: v["matched_code_percent"].as_f64().unwrap_or(0.0),
        fuzzy: v["fuzzy_match_percent"].as_f64().unwrap_or(0.0),
    };
    let overall = measure(&v["measures"], "All code".to_string());
    let mut categories = Vec::new();
    if let Some(arr) = v["categories"].as_array() {
        for c in arr {
            let id = c["id"].as_str().unwrap_or("").to_string();
            if id == "total" {
                continue;
            }
            categories.push(measure(&c["measures"], c["name"].as_str().unwrap_or(&id).to_string()));
        }
    }
    Some(Report { overall, categories })
}

pub fn file_sha1(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(sha1_hex(&bytes))
}

/// Small SHA-1 so the tool can check baserom/SCUS_974.65 without any dependency.
pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let ml = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((ml as u64).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x88F1BBBC),
                _ => (b ^ c ^ d, 0xCA27C874),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

pub fn fmt_bytes(n: u64) -> String {
    match n {
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / (1u64 << 20) as f64),
        n if n >= 1 << 10 => format!("{:.1} KB", n as f64 / 1024.0),
        n => format!("{n} B"),
    }
}

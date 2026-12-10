//! The OpenRAC-side checks the plan asks for, done on this machine: the portability
//! audit, patch dry-runs against an extraction, and the extracted asset inventory.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub kind: String,
    pub text: String,
}

/// Portability audit: the code that will not survive a 64-bit host, exactly the
/// hazards `openrac_rac4_debug_build_plan.md` names (long, int casts of pointers,
/// MIPS address literals).
pub fn portability(dir: &Path, max: usize) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in c_files(dir) {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let rel = p.strip_prefix(dir).unwrap_or(&p).display().to_string().replace('\\', "/");
        let mut in_block_comment = false;
        for (i, line) in text.lines().enumerate() {
            let t = line.trim();
            if t.starts_with("/*") {
                in_block_comment = !t.contains("*/");
                continue;
            }
            if in_block_comment || t.starts_with("//") || t.starts_with('#') {
                continue;
            }
            if is_long(line) {
                out.push(Finding {
                    file: rel.clone(),
                    line: i + 1,
                    kind: "long".to_string(),
                    text: t.to_string(),
                });
            }
            if let Some(pos) = ptr_cast(line) {
                out.push(Finding {
                    file: rel.clone(),
                    line: i + 1,
                    kind: "pointer cast to int".to_string(),
                    text: t.to_string().split_at(pos.min(t.len())).1.to_string(),
                });
            }
            for (lit, addr) in address_literals(line) {
                if (0x0010_0000..=0x01FF_FFFF).contains(&addr) {
                    out.push(Finding {
                        file: rel.clone(),
                        line: i + 1,
                        kind: "MIPS address literal".to_string(),
                        text: lit,
                    });
                }
            }
            if out.len() >= max {
                return out;
            }
        }
    }
    out
}

fn c_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "c" || x == "h") {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

fn is_long(line: &str) -> bool {
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == 'l' && line[i..].starts_with("long") {
            let before_ok = i == 0 || !line.as_bytes()[i - 1].is_ascii_alphanumeric() && line.as_bytes()[i - 1] != b'_';
            let after = i + 4;
            let after_ok = after >= line.len()
                || !line.as_bytes()[after].is_ascii_alphanumeric() && line.as_bytes()[after] != b'_';
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

/// `(int)x`, `(unsigned)x`, `(unsigned int)x` where the operand mentions a pointer.
fn ptr_cast(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' {
            let rest = line[i + 1..].trim_start();
            let cast = if rest.starts_with("unsigned int") {
                Some(12)
            } else if rest.starts_with("unsigned") {
                Some(8)
            } else if rest.starts_with("int") {
                Some(3)
            } else {
                None
            };
            if let Some(n) = cast {
                let after = rest[n..].trim_start();
                if after.starts_with(')') {
                    let operand = &after[1..after.len().min(30)];
                    if operand.contains('*') || operand.contains("->") {
                        return Some(i);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

/// 0x... literals on a line, with their value.
fn address_literals(line: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j > i + 2 {
                let lit = &line[i..j];
                if let Ok(v) = u32::from_str_radix(&line[i + 2..j], 16) {
                    out.push((lit.to_string(), v));
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------- patches

#[derive(Clone)]
pub struct PatchFile {
    pub name: String,
    pub target: String,
    pub hunks: usize,
    pub status: String,
    pub detail: String,
}

/// Dry-run every `.patch` in `patches` against `tree`: does each hunk land, at what offset?
/// Nothing is written; conflicts are what a real `git apply` would refuse.
pub fn dry_run(patches: &Path, tree: &Path, max_files: usize) -> Vec<PatchFile> {
    let mut out = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(patches) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "patch" || x == "diff") {
                files.push(p);
            }
        }
    }
    files.sort();
    for p in files {
        let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
        let Ok(text) = std::fs::read_to_string(&p) else {
            out.push(PatchFile { name, target: String::new(), hunks: 0, status: "unreadable".to_string(), detail: String::new() });
            continue;
        };
        for (target, hunks) in parse_patches(&text) {
            let (status, detail) = check_hunks(&hunks, &target, tree);
            out.push(PatchFile {
                name: name.clone(),
                target,
                hunks: hunks.len(),
                status,
                detail,
            });
            if out.len() >= max_files {
                return out;
            }
        }
    }
    out
}

struct Hunk {
    old_start: usize,
    lines: Vec<(u8, String)>,
}

/// One patch text can touch several files; split on `+++ ` and keep the hunk bodies.
fn parse_patches(text: &str) -> Vec<(String, Vec<Hunk>)> {
    let mut out: Vec<(String, Vec<Hunk>)> = Vec::new();
    let mut current: Option<(String, Vec<Hunk>)> = None;
    let mut hunk: Option<Hunk> = None;
    for line in text.lines() {
        if line.starts_with("+++ ") {
            if let Some(h) = hunk.take() {
                if let Some(c) = current.as_mut() {
                    c.1.push(h);
                }
            }
            let path = line[4..].split_whitespace().next().unwrap_or("");
            let path = path.strip_prefix("b/").unwrap_or(path).to_string();
            current = Some((path, Vec::new()));
            continue;
        }
        if line.starts_with("@@") {
            if let Some(h) = hunk.take() {
                if let Some(c) = current.as_mut() {
                    c.1.push(h);
                }
            }
            let range = line.split_whitespace().nth(1).unwrap_or("-0,0");
            let start = range.trim_start_matches('-').split(',').next().unwrap_or("0").parse().unwrap_or(1usize);
            hunk = Some(Hunk { old_start: start, lines: Vec::new() });
            continue;
        }
        if let Some(h) = hunk.as_mut() {
            if line.starts_with(' ') {
                h.lines.push((b' ', line[1..].to_string()));
            } else if line.starts_with('+') {
                h.lines.push((b'+', line[1..].to_string()));
            } else if line.starts_with('-') {
                h.lines.push((b'-', line[1..].to_string()));
            }
        }
    }
    if let Some(h) = hunk {
        if let Some(c) = current.as_mut() {
            c.1.push(h);
        }
    }
    out.extend(current);
    out
}

fn check_hunks(hunks: &[Hunk], target: &str, tree: &Path) -> (String, String) {
    let mut path = tree.to_path_buf();
    for seg in target.split('/') {
        if !seg.is_empty() {
            path.push(seg);
        }
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return ("file missing".to_string(), target.to_string()),
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut applied = 0;
    let mut offsets = Vec::new();
    let mut problems = Vec::new();
    for h in hunks {
        let start = h.old_start.saturating_sub(1);
        let mut found = None;
        for delta in 0..=60u32 {
            for sign in [0i32, 1, -1] {
                let at = (start as i64 + sign as i64 * delta as i64) as usize;
                if at >= lines.len() {
                    continue;
                }
                if matches(h, &lines, at) {
                    found = Some(sign as i64 * delta as i64);
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        match found {
            Some(0) => applied += 1,
            Some(d) => {
                applied += 1;
                offsets.push(d);
            }
            None => {
                problems.push(format!("hunk at line {} does not match", h.old_start));
            }
        }
    }
    if !problems.is_empty() {
        ("conflict".to_string(), problems.join("; "))
    } else if offsets.is_empty() {
        ("applies clean".to_string(), format!("{target} ({} hunks)", hunks.len()))
    } else {
        ("applies with offset".to_string(), format!("{target} offsets {offsets:?}"))
    }
}

fn matches(h: &Hunk, lines: &[&str], at: usize) -> bool {
    let mut i = at;
    for (kind, text) in &h.lines {
        match kind {
            b' ' => {
                if i >= lines.len() || lines[i].trim_end() != text.trim_end() {
                    return false;
                }
                i += 1;
            }
            b'-' => {
                if i >= lines.len() || lines[i].trim_end() != text.trim_end() {
                    return false;
                }
                i += 1;
            }
            _ => {}
        }
    }
    true
}

// ---------------------------------------------------------------- extraction

#[derive(Default, Clone)]
pub struct Extract {
    pub root: String,
    pub level_dirs: usize,
    pub wads: usize,
    pub banks: usize,
    pub textures: usize,
    pub sounds: usize,
    pub raws: usize,
    pub disc_files: Vec<String>,
    pub missing_levels: Vec<String>,
}

/// Count the extracted assets under an OpenRAC extraction folder: the per-level WADs,
/// the sound banks, the textures, and which level numbers are present.
pub fn extract_audit(dir: &Path, expected: &[String]) -> Extract {
    let mut out = Extract { root: dir.display().to_string(), ..Default::default() };
    let mut seen: Vec<String> = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let name = d.file_name().unwrap_or_default().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        let is_level = lower.starts_with("level") || lower.starts_with("l0") && lower.len() > 2;
        let mut wads = 0;
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                let ext = p.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
                match ext.as_str() {
                    "wad" => out.wads += 1,
                    "bnk" => out.banks += 1,
                    "arw" => out.textures += 1,
                    "vb" | "seq" => out.sounds += 1,
                    "raw" => out.raws += 1,
                    "iso" => out.disc_files.push(p.display().to_string()),
                    _ => {}
                }
            }
        }
        if is_level {
            out.level_dirs += 1;
            seen.push(lower);
        }
    }
    out.missing_levels = expected
        .iter()
        .filter(|l| !seen.iter().any(|s| s.contains(&l.to_ascii_lowercase())))
        .cloned()
        .collect();
    out
}

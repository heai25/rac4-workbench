//! Settings: the repository, the tool paths, the matching defaults. Saved to
//! `%APPDATA%\rac4-workbench\settings.json` so the tool remembers everything.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

pub const DEFAULT_REPO: &str = r"C:\Users\irish\OneDrive\Desktop\ratchet-deadlock-port";

/// One switch in the tools panel: an on/off state plus an optional value
/// (the chosen option, a path, a number). Kirikae-style.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct SwitchState {
    pub on: bool,
    pub value: String,
}

impl Default for SwitchState {
    fn default() -> Self {
        Self { on: false, value: String::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// the rac4-decomp checkout
    pub repo: String,
    /// python to run tools/*.py with (the venv's is picked automatically when present)
    pub python: String,
    /// Git Bash, for tools/*.sh
    pub bash: String,
    /// owner name for tools/claims.py and wave workers
    pub owner: String,
    /// folder made by `wrenchbuild unpack` (the level overlays), empty = private/overlays
    pub overlays: String,
    /// parallel compiler jobs for tools/build.sh
    pub jobs: usize,
    /// us = SCUS_974.65, pal = SCES_532.85
    pub version: String,
    /// runs a wave worker may spend per function
    pub budget: usize,
    /// functions per wave plan
    pub wave_count: usize,
    /// worker claims per claim call
    pub wave_claim: usize,
    pub max_size: usize,
    pub min_size: usize,
    /// extra KEY=value lines passed to every command
    pub extra_env: String,
    pub save_logs: bool,
    /// where run logs go; empty = %LOCALAPPDATA%\rac4-workbench\runs
    pub log_dir: String,
    pub recent_funcs: Vec<String>,
    pub recent_waves: Vec<String>,
    pub recent_ids: Vec<String>,
    /// folder the game picker scans for the Deadlocked binaries (elf/iso)
    pub game_dir: String,
    /// the selected game binary (path), "" = none
    pub game_selected: String,
    /// tool switches: key = tool id (enable) or "<tool>.<option>" (a flag/option).
    /// Persisted so the tools panel remembers what you flipped.
    pub tool_sw: HashMap<String, SwitchState>,
    /// Ghidra install dir (the one with support\analyzeHeadless.bat); "" = auto-detect
    pub ghidra_dir: String,
    /// the ELF the Ghidra panel analyses; "" = <repo>\baserom\<version>\main.elf
    pub ghidra_elf: String,
    /// folder with the Ghidra sweep's clean per-level inventories
    /// (functions_<nn>_<name>.clean.tsv); the Levels tab lists them per level
    pub sweep_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        Settings {
            repo: DEFAULT_REPO.to_string(),
            python: "python".to_string(),
            bash: r"C:\Program Files\Git\bin\bash.exe".to_string(),
            owner: "strata".to_string(),
            overlays: String::new(),
            jobs: 8,
            version: "us".to_string(),
            budget: 6,
            wave_count: 24,
            wave_claim: 2,
            max_size: 400,
            min_size: 0,
            extra_env: String::new(),
            save_logs: true,
            log_dir: format!(r"{local}\rac4-workbench\runs"),
            recent_funcs: Vec::new(),
            recent_waves: Vec::new(),
            recent_ids: Vec::new(),
            game_dir: String::new(),
            game_selected: String::new(),
            tool_sw: HashMap::new(),
            ghidra_dir: String::new(),
            ghidra_elf: String::new(),
            sweep_dir: r"C:\Users\irish\rac4_iso\func_inventory".to_string(),
        }
    }
}

pub fn settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("rac4-workbench").join("settings.json")
}

pub fn load() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(Settings::default)
}

pub fn save(s: &Settings) {
    let p = settings_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(&p, t);
    }
}

/// The python to use: the repo's venv when it has one, else the configured one.
pub fn python_for(s: &Settings) -> PathBuf {
    let venv = PathBuf::from(&s.repo).join("venv").join("Scripts").join("python.exe");
    if venv.is_file() {
        return venv;
    }
    PathBuf::from(if s.python.is_empty() { "python" } else { &s.python })
}

pub fn repo(s: &Settings) -> PathBuf {
    PathBuf::from(if s.repo.is_empty() { DEFAULT_REPO } else { &s.repo })
}

pub fn log_dir(s: &Settings) -> PathBuf {
    if !s.log_dir.is_empty() {
        return PathBuf::from(&s.log_dir);
    }
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(local).join("rac4-workbench").join("runs")
}

/// Remember a value at the front of a recent list (max 12).
pub fn remember(list: &mut Vec<String>, value: &str) {
    if value.is_empty() {
        return;
    }
    list.retain(|v| v != value);
    list.insert(0, value.to_string());
    list.truncate(12);
}

impl Settings {
    /// The stored state for a switch key (tool id, or "<tool>.<option>"), or a default.
    pub fn sw(&self, key: &str) -> SwitchState {
        self.tool_sw.get(key).cloned().unwrap_or_default()
    }
    /// Whether a switch is on.
    pub fn sw_on(&self, key: &str) -> bool {
        self.tool_sw.get(key).is_some_and(|s| s.on)
    }
    /// A switch's value ("" when unset).
    pub fn sw_val(&self, key: &str) -> String {
        self.tool_sw.get(key).map(|s| s.value.clone()).unwrap_or_default()
    }
    /// Set a switch's on/value, keeping the map tidy.
    pub fn set_sw(&mut self, key: &str, state: SwitchState) {
        self.tool_sw.insert(key.to_string(), state);
    }
}

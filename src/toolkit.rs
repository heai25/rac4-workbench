//! The tools shown in the Kirikae-style switches panel: each repo tool with an
//! enable/disable switch and its flag/option switches. The panel reads this table
//! and persists the flip states in `Settings.tool_sw` (key = tool id to enable, or
//! "<tool>.<option id>" for a flag/option).

use crate::settings;

/// What kind of control an option switch draws.
#[derive(Clone, Copy)]
pub enum OptKind {
    /// a boolean flag, passed as `value` when on (e.g. "--diff")
    Flag(&'static str),
    /// a numeric value with a hint (e.g. a count)
    Value(&'static str),
    /// free text (e.g. a path or an arm name)
    Text(&'static str),
}

pub struct ToolOpt {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: OptKind,
    pub help: &'static str,
    /// default on/value applied the first time the panel sees the switch
    pub default_on: bool,
    pub default_value: &'static str,
}

pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub opts: &'static [ToolOpt],
}

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "try",
        name: "try_func.py",
        help: "compile one candidate in build/try/<func>/ and compare it with retail",
        opts: &[
            ToolOpt { id: "diff", label: "--diff", kind: OptKind::Flag("--diff"), help: "compare the candidate against the retail assembly", default_on: true, default_value: "" },
            ToolOpt { id: "nobudget", label: "--no-budget", kind: OptKind::Flag("--no-budget"), help: "ignore the wave budget for this run", default_on: false, default_value: "" },
            ToolOpt { id: "arm", label: "arm name", kind: OptKind::Text("work dir suffix"), help: "pass --arm=NAME to build in a separate arm folder", default_on: false, default_value: "" },
        ],
    },
    Tool {
        id: "wave",
        name: "wave.py",
        help: "plan, claim, status, land and stage matching waves",
        opts: &[
            ToolOpt { id: "queue", label: "--queue", kind: OptKind::Flag("--queue"), help: "plan a queue wave (many workers share it)", default_on: true, default_value: "" },
            ToolOpt { id: "main", label: "--main", kind: OptKind::Flag("--main"), help: "plan from the main program only", default_on: false, default_value: "" },
            ToolOpt { id: "near", label: "--near", kind: OptKind::Flag("--near"), help: "include near-miss functions", default_on: false, default_value: "" },
            ToolOpt { id: "count", label: "count", kind: OptKind::Value("functions per wave"), help: "--count N", default_on: false, default_value: "24" },
            ToolOpt { id: "budget", label: "budget", kind: OptKind::Value("runs per function"), help: "--budget N", default_on: false, default_value: "6" },
        ],
    },
    Tool {
        id: "progress",
        name: "progress.py",
        help: "count matched functions/code and write progress/report.json",
        opts: &[
            ToolOpt { id: "write", label: "--write", kind: OptKind::Flag("--write"), help: "write the report instead of only printing it", default_on: false, default_value: "" },
            ToolOpt { id: "check", label: "--check", kind: OptKind::Flag("--check"), help: "verify the committed report is current (no disc needed)", default_on: false, default_value: "" },
        ],
    },
    Tool {
        id: "build",
        name: "build.sh",
        help: "compile the decompilation with the SN toolchain",
        opts: &[
            ToolOpt { id: "jobs", label: "JOBS", kind: OptKind::Value("parallel jobs"), help: "the JOBS environment variable", default_on: false, default_value: "8" },
        ],
    },
    Tool {
        id: "levels",
        name: "levels.py",
        help: "dump, config and check the level tables from the disc",
        opts: &[],
    },
    Tool {
        id: "claims",
        name: "claims.py",
        help: "the atomic local claims: claim, release, who, list, lock, unlock",
        opts: &[],
    },
    Tool {
        id: "matchmap",
        name: "match_map.py",
        help: "write and check the match map (which src/ functions match the disc)",
        opts: &[],
    },
    Tool {
        id: "structs",
        name: "auto_structs.py",
        help: "prepare, check and adopt auto-generated structs",
        opts: &[],
    },
];

/// The switch key for a tool's enable state.
pub fn enable_key(tool: &Tool) -> String {
    tool.id.to_string()
}

/// The switch key for one of a tool's options.
pub fn opt_key(tool: &Tool, opt: &ToolOpt) -> String {
    format!("{}.{}", tool.id, opt.id)
}

/// Every switch key in the table (used to seed defaults and for "All off").
pub fn all_keys() -> Vec<String> {
    let mut out = Vec::new();
    for t in TOOLS {
        out.push(enable_key(t));
        for o in t.opts {
            out.push(opt_key(t, o));
        }
    }
    out
}

/// Seed the default state for any switch the settings do not have yet.
pub fn seed_defaults(map: &mut std::collections::HashMap<String, settings::SwitchState>) {
    for t in TOOLS {
        // tools start enabled so their run buttons work out of the box
        map.entry(enable_key(t)).or_insert_with(|| settings::SwitchState {
            on: true,
            value: String::new(),
        });
        for o in t.opts {
            map.entry(opt_key(t, o)).or_insert_with(|| settings::SwitchState {
                on: o.default_on,
                value: o.default_value.to_string(),
            });
        }
    }
}

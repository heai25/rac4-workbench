# Rac4 Workbench — tool reference

The workbench is a front end over the rac4-decomp repository's own tooling: it
never edits the repo's scripts, and candidate C files are written only to
`build/try/<func>/`. The side panel's **Tools** section exposes each repo tool
as a switch — flip it on/off, set its flag/option switches, press **▶** to run
it with the current flags. The switch states persist between runs.

This page lists every tool the workbench drives. The source of truth for the
switch panel is `src/toolkit.rs`; command shapes are verified against the repo.
Version selection (`us` / `pal`) in the Repository section sets `RAC_VERSION`
for the version-aware tools below (default `us`).

## 1. `try_func.py` — compile and compare one candidate

Compiles a single candidate C file and compares it against the retail bytes.
This is the per-function matching workhorse: point it at a candidate
(`build/try/<func>/pN.c`), it builds with the SN toolchain and reports a
verdict.

- Command: `venv/bin/python tools/try_func.py FUNC pN.c [--diff] [--no-budget] [--arm=NAME]`
- Work dir: `build/try/<func>/`; arms go to `build/try/<func>/NAME/`.
- Verdicts (appended to `build/try/<func>/runs.log` as `"<cand> <verdict>"`,
  compile log copied to `log.txt`): `EXACT`, `BYTES n/size`,
  `SIZE ours X / retail Y`, `COMPILE failed`, `COMPILE (name not defined)`.
- Panel switches:
  - `--diff` (default on) — compare the candidate against the retail assembly.
  - `--no-budget` — ignore the wave budget for this run.
  - `arm name` — text; passed as `--arm=NAME` to build in a separate arm folder.

## 2. `wave.py` — matching waves

Plans, claims, tracks, lands and stages matching waves — the batch workflow
that groups functions for coordinated matching.

- Subcommands:
  - `plan NAME [funcs...] [--queue] [--main] [--level NN] [--count N] [--budget N] [--min-size F] [--max-size F] [--near] [--near-max F]`
  - `claim WAVE ID --count N`
  - `status NAME`
  - `land NAME [--reject ...] [--dry-run]`
  - `stage [funcs...] [--max F]`
- Panel switches:
  - `--queue` (default on) — plan a queue wave that many workers share.
  - `--main` — plan from the main program only.
  - `--near` — include near-miss functions.
  - `count` — `--count N`, functions per wave (default 24).
  - `budget` — `--budget N`, runs per function (default 6).

## 3. `progress.py` — progress reports

Counts matched functions and code from `config/<ver>/map.tsv` (no disc needed)
and writes the report the Progress tab's bars read: `progress/report.json`
(US) or `progress/pal/report.json` (PAL).

- Command: `tools/progress.py [--version us|pal] [--write] [--check]`
- `--write` — write the report instead of only printing it.
- `--check` — verify the committed report is current (fails when a landing
  changed the numbers and nobody re-ran `--write`).

## 4. `build.sh` — build the decompilation

Compiles the decompilation with the SN Systems toolchain
(SN Systems ProDG, `ee-gcc` 2.95.3). Companion scripts `build_libgcc.sh` and
`build_libm.sh` build the libgcc/libm pieces.

- Panel switch: `JOBS` — parallel jobs (default 8), applied as the `JOBS`
  environment variable.

## 5. `levels.py` — level tables

Dumps the level ELFs out of the disc image and generates/checks the level
tables used by the Levels tab.

- Command: `tools/levels.py [--version us|pal] dump|config|check [--iso PATH]`

## 6. `claims.py` — atomic function claims

Coordinates who is matching which function, so two contributors never work the
same function at once (required by the repo's worker rules).

- Commands: `claim|release|who OWNER [funcs...]`, `list`,
  `lock OWNER` / `unlock OWNER`.

## 7. `match_map.py` — the match map

Writes and checks `config/<ver>/map.tsv`: where each `src/` function (and each
near miss) sits on the disc and whether its compiled C matches there.
`progress.py` counts from this map, and `tools/match_map.py --check` is the CI
green-check.

- Command: `tools/match_map.py [--version us|pal] --write | --check | --update-native SOURCE...`
- `--write` needs a build and the disc dumps; `--check` does not.

## 8. `auto_structs.py` — auto-generated structs

Prepares, checks and adopts auto-generated structs for the decomp.

- Commands: `prepare [CLASS] [N]`, `check`, `adopt`.

## Also driven by the workbench

- `nonmatching.py` — the Try tab's **nonmatching readme** button runs
  `tools/nonmatching.py readme` (the other subcommands — `stage func=path
  "VERDICT"`, `drop func` — follow the repo's near-miss rules).
- **Setup & build tab** — environment setup commands: cloning the documented
  toolchain/m2c/asm-differ mirrors, building the `venv`, `tools/setup_asm.sh`
  for the retail disassembly, and the repo build entry points.

---

*Generated 2026-12-13 from `src/toolkit.rs` and the repo's verified command
shapes. If the switch table changes, update this page in the same commit.*
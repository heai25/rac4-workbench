# Rac4 Workbench — tool reference

The workbench is a front end over the rac4-decomp repository's own tooling: it
never edits the repo's scripts, and candidate C files are written only to
`build/try/<func>/`. The side panel's **Tools** section exposes each repo tool
as a switch — flip it on/off, set its flag/option switches, press **▶** to run
it with the current flags. This page is also rendered by the app's **Tools**
tab (embedded from this file at compile time, so the tab and the page never
drift).

Version selection (`us` / `pal`) in the Repository section sets `RAC_VERSION`
for the version-aware tools below (default `us`). Every command the workbench
runs gets `WINEDEBUG=-all`, `JOBS` and `RAC_VERSION`, plus any extra env.

---

## 1. `try_func.py` — compile and compare one candidate

**Functions.** Try C for one function without touching `src/`: compile the
candidate through the real pipeline and compare it with retail the way
`tools/audit_matches.py` does. This is the per-function matching workhorse —
point it at a candidate, it builds with the SN toolchain and reports a
verdict; several candidates at once give one verdict each.

**Base code.** `tools/try_func.py` (~9.9 KB, ported from rac1-decomp). The
candidate holds the function definition plus the declarations it needs. If the
function is already defined in `src/` (a match being cleaned up), the candidate
replaces that definition in a scratch copy of its file, so the file's other
declarations stay in scope; otherwise it is compiled on its own with
`#include "common.h"` added when it has none. A `/* cflags: ... */` on the
first lines applies, as in `tools/build.sh`. Compiles run through
`tools/cc.sh` (the SN ProDG `ee-gcc` 2.95.3 wrapper — in the container on
Linux, native Git Bash on Windows). All work happens in `build/try/<func>/`:
candidates `pN.c`, separate arms in `build/try/<func>/NAME/`, verdicts appended
to `runs.log` as `"<cand> <verdict>"`, compile log copied to `log.txt`.

**Commands.**

- `venv/bin/python tools/try_func.py func_XXXXXXXX candidate.c` → verdict
- `... candidate.c --diff` → plus the differing words
- `... c1.c c2.c c3.c` → one verdict each

**Verdicts.** `EXACT` · `BYTES n/size` · `SIZE ours X / retail Y` ·
`COMPILE failed` · `COMPILE (name not defined)`.

**Workbench switches.** `--diff` (default on) — compare against the retail
assembly; `--no-budget` — ignore the wave budget for this run; `arm name` —
text, passed as `--arm=NAME` to build in a separate arm folder.

**Driven from.** the **Try** tab (editor + run) and the side panel ▶.

---

## 2. `wave.py` — matching waves

**Functions.** Plans, hands out and lands waves of worker agents — the batch
workflow that groups functions for coordinated matching (docs/agents/
agent-workflow.md, queue.md, worker.md). `plan` picks functions (the ones
named, or the next ones from the catalogue), starts a fresh BUDGET of
try_func runs for each, writes each one's `CONTEXT.md` packet and prints the
workers' prompts — one per function, or with `--queue` one line for every
queue worker. `claim` hands a queue worker the next N functions with each
one's packet (calls, globals, assembly, an m2c draft, matched C to start
from). `status` prints one line per function: best verdict, runs used, best
candidate. `land` lands verified functions into `src/`. `stage` stages
functions for landing.

**Base code.** `tools/wave.py` (~22.5 KB, ported from rac1-decomp with the
same commands and protocols, on this repository's build and audit). Waves live
under `build/waves/<name>/` (CONTEXT.md packets and their runs); it reads the
catalogues (`config/functions.tsv`, `config/overlay_functions.tsv`), coordinates
ownership through `tools/claims.py`, and lands through the repo's match
pipeline.

**Commands.**

- `plan NAME [funcs...] [--queue] [--main] [--level NN] [--count N] [--budget N] [--min-size F] [--max-size F] [--near] [--near-max F]`
- `claim NAME ID [--count N]` · `status NAME` · `land NAME [--reject ...] [--dry-run]` · `stage [funcs...] [--max F]`

**Workbench switches.** `--queue` (default on) — plan a queue wave many
workers share; `--main` — main program only; `--near` — include near-miss
functions; `count` — `--count N`, functions per wave (default 24); `budget` —
`--budget N`, runs per function (default 6).

**Driven from.** the **Waves** tab and the side panel ▶.

---

## 3. `progress.py` — progress reports

**Functions.** Counts how much of each version is matched C and writes the
objdiff-style report the Progress tab's bars read. Needs no game data or
toolchain: everything comes from `src/`, `nonmatching/` and the version's
committed tables (`config/<version>/`: `inventory.tsv`, `frontend_pairs.tsv`,
`functions.tsv`, `map.tsv`).

**Base code.** `tools/progress.py` (~14.8 KB, adapted from rac3-uya-decomp-pal;
rac1-decomp's units and categories). Report v2 shape: `measures` (overall),
`categories` (24 groups), `units` (per-level and unit breakdowns). The US
report (`SCUS_974.65`, the primary target and ByteMatch's default version) is
`progress/report.json`; the PAL one (`SCES_532.85`) is
`progress/pal/report.json`. `--check` verifies the committed report is current
(CI) — it fails when a landing changed the numbers and nobody re-ran
`--write`.

**Commands.** `tools/progress.py [--version us|pal] [--write] [--check]`

**Workbench switches.** `--write` — write the report instead of only printing
it; `--check` — verify currency without the disc.

**Driven from.** the **Progress** tab buttons and the Setup tab one-click list.

---

## 4. `build.sh` — build the decompilation

**Functions.** Compiles the decompilation with the SN toolchain — the objects
`match_map.py --write` searches and the build the disc comparison runs against.

**Base code.** `tools/build.sh` drives `ee-gcc` 2.95.3 from
`toolchain/sn-prodg-3.01` over `src/` into `build/obj/` with each file's own
flags; `build_libgcc.sh` and `build_libm.sh` build libgcc and libm the same
way. `JOBS` (environment variable) controls parallelism. On Windows the
compile path goes through Git Bash and `tools/cc.sh`, which hands the 32-bit
drivers a Windows absolute path so they find `cpp`/`cc1`/`as`.

**Workbench switch.** `JOBS` — parallel jobs (default 8).

**Driven from.** the **Setup & build** tab and the side panel ▶.

---

## 5. `levels.py` — level tables

**Functions.** The discs' programs, from the ISO to the build's targets: dump
the main/frontbin/level ELFs out of the disc image, generate the level tables,
and check the dumps against the committed tables.

**Base code.** `tools/levels.py` (~22.5 KB). `dump` reads `baserom/<ID>.iso`
(a plain 2048-byte ISO 9660 image — CHD frames must be strided to 2048 first)
and writes `baserom/<version>/{main.elf, frontbin.elf}` plus the 47 level
ELFs; `config` writes `config/<version>/levels.tsv` and `programs.tsv`;
`check` verifies the dumps agree. `--iso PATH` reads an existing image in
place. Versions: `us` (`SCUS_974.65`, default and primary) and `pal`
(`SCES_532.85`, "Ratchet: Gladiator"); `--version` or `RAC_VERSION` selects
one. `baserom/SCUS_974.87.iso` is a beta: reference only, never read here.

**Commands.** `tools/levels.py [--version us|pal] dump|config|check [--iso PATH]`

**Driven from.** the **Levels** tab and the Setup tab one-click list.

---

## 6. `claims.py` — atomic function claims

**Functions.** Shared claims so several agents (Claude waves, a GPT agent, a
person) can match and land in one checkout without doing the same function
twice or overwriting each other's files. Claim a function before working on
it.

**Base code.** `tools/claims.py` (~5.5 KB). A claim is the file
`build/claims/<func>` holding its owner and the time. Creating it is atomic,
so of two agents claiming one function only one gets it: `claim` prints
`claimed` or `taken by <owner>` per function and exits 1 if any was taken.
`lock OWNER` / `unlock OWNER` take and release the landing lock.

**Commands.** `claim|release|who OWNER [funcs...]` · `list [OWNER]` ·
`lock OWNER` · `unlock OWNER`.

**Driven from.** the **Claims** tab and the side panel ▶.

---

## 7. `match_map.py` — the match map

**Functions.** Writes and checks `config/<version>/map.tsv`: where each
`src/` function (and each near miss) is on one disc and whether its compiled C
matches there. `progress.py` counts from this map, and `tools/inventory.py`
takes a matched place's start and end as proven.

**Base code.** `tools/match_map.py` (~35 KB). `--write` (needs a build and the
dumps) searches each function's compiled code (`build/obj/`, libgcc, libm) in
the section that holds its kind of code, comparing words with only the fields
its object relocates masked (`retail.fields()`, as `tools/audit_matches.py`
does). Statuses: `match` (found — with places and closeness percent),
`differs` (the C builds to the other version's bytes only), `nomatch` /
`other` (catalogued or native placements that do not match), `near` / `none`
(near misses from `nonmatching/`). `--check` verifies every `src/` function
and near miss has an up-to-date row — CI, no disc needed. `--update-native
SOURCE...` re-checks selected native C sources and retains unrelated rows. The
map file is committed: names, addresses, sizes; no bytes.

**Commands.** `tools/match_map.py [--version us|pal] --write | --check | --update-native SOURCE...`

**Driven from.** the **Checks** tab, the side panel ▶, and the Setup tab
(`--write`).

---

## 8. `auto_structs.py` — auto-generated structs

**Functions.** Automatic decompilation of small functions with structures built
from the assembly alone.

**Base code.** `tools/auto_structs.py` (~14.7 KB). m2c prints member accesses
on pointers of unknown type as `arg0->unk20`; this tool turns them into real
C: for every variable accessed that way it declares a structure whose members
sit at the offsets used (named by offset, `f20`), takes each member's type from
how m2c uses it (the declared type of the variable it is loaded into or stored
from, a cast, a call through it, a further `->`), and rewrites the accesses.
The result is compiled with the retail pipeline (`tools/cc.sh`) in four
variants and compared with retail. No outside material is used: everything
comes from the retail bytes and m2c's output. `prepare [CLASS] [N]` picks the
smallest functions not in `src/` yet (CLASS: `overlay`, the default, or
`main`); `check` and `adopt` verify and take them.

**Commands.** `prepare [CLASS] [N]` · `check` · `adopt`.

**Driven from.** the **Claims** tab buttons (prepare / check) and the side
panel ▶.

---

## Also driven by the workbench

- **`nonmatching.py`** — near misses (docs/contributing/nonmatching.md):
  `nonmatching/<area>/func_X.c` plus the table in `nonmatching/README.md`
  (ported from rac1-decomp). `readme` regenerates legacy rows and retains the
  curated PAL rows; `stage func_X=path/to/candidate.c "VERDICT"` stores a
  candidate as the function's near miss (with a first-line comment giving the
  verdict) unless the one already there is as close, and rewrites the README;
  `drop func_X` removes a near miss (the function matched) and rewrites it.
  The first line of every file says what still differs, e.g.
  `/* Not matching yet: BYTES 5/64 (tools/try_func.py func_X --diff). Not part
  of the build. */`. The **Claims** tab's near-miss helpers run it.
- **Setup & build tab** — the prerequisite checklist (disc ISO + SHA-1,
  toolchains, venv, overlays, asm) plus one-click buttons: cloning the
  documented toolchain/m2c/asm-differ mirrors, building the `venv`,
  `tools/setup_asm.sh` for the retail disassembly, `levels.py` dumps/check/
  config, `build.sh`, `match_map.py --write`, and `progress.py --write` for
  both versions.

## Full catalog — every tool in `tools/`

The eight tools above are the workbench-driven core. The rest of the repo's
tooling, grouped by role:

### Catalogues and inventories

- **`inventory.py`** — every function of the programs of one disc, found from
  the binaries alone; writes `config/<version>/inventory.tsv`.
- **`gen_function_list.py`** — writes `config/functions.tsv`: every function
  splat found (name, address, size, segment). Names/addresses/sizes only, no
  retail bytes, so it is committed; the progress report reads it.
- **`level_catalogue.py`** — every distinct function of the levels once, plus
  frontbin's pairs; feeds `config/overlay_functions.tsv` (the Levels tab's
  denominator).
- **`find_functions.py`** — finds function boundaries in a level `.text`
  section (handling data embedded inside functions) and writes
  `config/symbol_addrs.txt`.
- **`layout.py`** — the level id ↔ directory ↔ src mapping (`L01` →
  `1_dreadzone_station` → `src/overlays/l01_dreadzone_station`).
- **`gen_progress_report.py`** — overlay id/directory helpers for the progress
  report generation.
- **`gen_overlay_asm.py`** — generates the overlay assembly and reports
  functions that contain invalid instructions (data embedded in them).
- **`asm_programs.py`** — the assembly of a disc's programs, one `.s` per
  function, from the dumps.

### Image, ELF and library tools

- **`unpack_wad.py`** — unpacks the retail image (the `WAD` header inside
  `.rodata` of the unpacked blob) into sections.
- **`split_image.py`** — splits the unpacked retail image into its sections
  and rebuilds an ELF from the 16-byte-header custom executable format.
- **`split_overlays.py`** — `(address, size, code)` rows of one `.text`
  section for overlay analysis.
- **`elf_layout.py`** — locates compiled functions by their ELF section
  ownership (which section a function landed in).
- **`build_levels.py`** — builds a disc's programs from their assembly and
  checks each against the disc.
- **`map_archive.py`** — pairs the functions of a Sony library archive
  (libc.a, libm.a, …) with retail functions by masked code; writes
  `config/<name>.tsv` (member, symbol, address, size).
- **`map_libgcc.py`** — same for the libgcc objects (`build/libgcc/*.o`);
  writes `config/libgcc.tsv`.

### Matching, diffing and audits

- **`audit_matches.py`** — checks every compiled function against the retail
  image: reads `build/obj/*.o` (from `build.sh`) and compares each
  `func_XXXXXXXX` with the retail bytes at that address. The audit the repo's
  verdicts are judged by.
- **`diff_func.py`** — shows one compiled function next to the retail one,
  word by word; `=` marks words equal after masking relocatable fields, `!`
  marks differences.
- **`check_func.py`** — try C for one function against a disc's bytes; prints
  the work left with its assembly.
- **`compare_variants.py`** — compares compiler variants against retail
  functions from a SPEC.tsv (`name<TAB>retail_addr_hex` rows).
- **`try_variants.py`** — tries several C variants of the same function
  (v1, v2, … in one file) against retail in one go.
- **`audit_relocs.py`** — address → digest of every function of one overlay,
  and how often each digest occurs (relocation audit).
- **`audit_pal_relocs.py`** — audits relocation targets of exact C written for
  the PAL disc.
- **`check_pal_signatures.py`** — checks PAL function prototypes against
  `config/pal/signatures.tsv`.
- **`retail.py`** — helper module: reads the retail image's sections and
  compares code with relocatable fields masked (`normalise()`: opcode and
  registers kept; j/jal targets, `lui` and load immediates masked).
- **`dnas.py`** — the protected blocks of level 39's DNAS client code and the
  build step that makes them.

### EE compiler and assembler profiles

- **`eeas.py`** — Sony's assembler, ee-as 2.10-ee-001003-1, for the `@eeas`
  profile marker.
- **`ee296.py`** — original EE-GCC 2.96 profile (distinct from the mislabeled
  local SN directory).
- **`ee29_01.py`** — runs the pinned, isolated Linux EE-GCC 2.9-ee-991111-01
  C compiler.
- **`ee32_030210.py`** / **`ee32_030926.py`** / **`ee32_040921.py`** — the
  pinned original EE-GCC 3.2 beta profiles (030210 on Windows, 030926 and
  040921 isolated), each without output edits.
- **`ps2eeas_dli.py`** — ps2eeas's instruction handling for `dli R, C`.
- **`ps2eeas_lis.py`** — expands single-precision `li.s` constants the way
  retail's assembler did.
- **`ps2eeas_nops.py`** — the nop-padding ps2eeas inserted after labels and
  FP compare/branch pairs (rule set used to reproduce retail assembly).
- **`ps2eeas_sdata.py`** — section tracking (`(current, previous)` after a
  directive line) for `.sdata` emission.
- **`ps2eeas_stabs.py`** — drops the stabs debug directives of `-g` builds
  while keeping their labels.

### Cross-port, recompiler and agent

- **`crossport_tool.py`** — cross-port donor matcher: joins RAC4 functions
  against public decomp catalogues (drives the **Cross-port** tab).
- **`convert_gl_to_us.py`** — joins the decomp's `config/pal/map.tsv` and
  `config/us/map.tsv` to translate ratchet-gladiator-native's
  `fn_bounds_gl.tsv` and `port/stubs.txt` to USA Ratchet: Deadlocked
  (SCUS-97465); writes `fn_bounds_us.tsv` and `stubs_us.txt` and reports any
  unmapped PAL-specific addresses.
- **`adopt_foreign.py`** — pulls matched functions (and their fixes) out of a
  collaborator's branch: scans a foreign ref vs local using each side's
  `map.tsv`, classifies same/missing/theirs-match/both-match/local-match, and
  `--apply` copies only the adopt paths, never touching local matches or
  uncommitted work.
- **`decomp_agent_tool.py`** — the RAC4 decomp agent tool: discovers unmatched
  functions, decodes R5900 asm, drives the matching loop.
- **`install_decomp_agent.py`** — bootstraps the RAC4 decomp agent: checks
  tools, sets the repo-local git author.
- **`rac4_mcp_server.py`** — Strata AI MCP server for rac4-decomp: exposes the
  decomp agent tools over MCP.

### Build helpers and shell scripts

- **`build_all.sh`** — build everything (main + libraries + levels) in order.
- **`cc.sh`** — the SN ProDG `ee-gcc` 2.95.3 wrapper every compile goes
  through (32-bit drivers get Windows absolute paths).
- **`build_libgcc.sh`** / **`build_libm.sh`** — build libgcc and libm the same
  way as `build.sh`.
- **`setup_asm.sh`** — sets up the retail disassembly (`asm/`).
- **`get_newlib.sh`** — fetches the newlib sources the library builds need.
- **`elf_test_objects.py`** — small synthetic ELF32/MIPS objects for reader and
  assembler regression tests.

### Tests

- **`test_*.py`** (16 files) — regression tests for the tooling itself:
  `test_audit_relocs.py`, `test_audit_pal_relocs.py`, `test_cc_routes.py`,
  `test_crossport_tool.py`, `test_ee29_01.py`, `test_ee32_040921.py`,
  `test_ee32_profiles.py`, `test_elf_layout.py`, `test_function_readers.py`,
  `test_inventory_proven.py`, `test_layout_definitions.py`,
  `test_match_map.py`, `test_nonmatching.py`, `test_pal_signatures.py`,
  `test_ps2eeas_nops.py`, `test_try_func.py`, `test_wave_plain.py`.

---

## How the switch panel works

`src/toolkit.rs` is the source of truth for the Tools panel: every tool has an
enable switch plus its flag/option switches (boolean flags, numeric values, or
free text). The flips persist in `Settings.tool_sw` (key = tool id, or
`<tool>.<option>` for one option); tools start enabled so the run buttons work
out of the box, and **All off** clears the table. The **▶** button runs the
tool with exactly the current flags, and every run appears colour-coded in the
Console tab.

The panel carries 19 tools: the eight driven from tabs above, plus
`audit_matches.py`, `diff_func.py`, `check_func.py`, `convert_gl_to_us.py`
(with the map.tsv / bounds / stubs paths prefilled), `adopt_foreign.py`
(`--foreign` ref, `--fetch`, `--apply`), `crossport_tool.py` (`--status`,
`--index`, `--match`), `inventory.py` (`--write`), `gen_function_list.py`,
`build_levels.py` (`--asm`, `-P`), `unpack_wad.py` (src/dst paths), and `rs2c_convert.py` (input path, `--endpoint`, `--model`, `--check`, `--force`). The
remaining repo scripts are libraries, compiler profiles, or tests with no
standalone run action; they are catalogued above and run from a terminal.

---

*Generated 2026-12-15 from `src/toolkit.rs`, the repo tool scripts' own
docstrings, and the verified command shapes. The Tools tab renders this file
via `include_str!`. If the switch table or a tool's interface changes, update
this page in the same commit.*
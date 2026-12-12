# Shared overlay func_L00_005xxxxx — anchor on matched neighbours

These rows are **shared overlay gameplay/engine functions (not libm)**. They live
in the L00 shared overlay (`src/overlays/shared/`), address space
**0x00500A74 – 0x0058E040**, and are Insomniac game/Moby/mission routines
compiled from the same `.c` translation units as the matched files right next to
them. The fastest way to discover and match them is to **anchor on the already
matched 100.00 neighbours** rather than tackling a function cold.

> UI note: a function-browser table filtered to size >= 400 / area = shared
> (4,704 rows of 15,007) may show `addr` and `size` as `00000000 / 0` — a parse
> display quirk for overlay rows whose real address is encoded in the name
> `func_L00_<ADDR>`. Get exact sizes from `config/overlay_functions.tsv`.

## Why these are high-value shared overlay targets

- **Address space (0x00500A74 – 0x0058E040):** the L00 shared overlay
  (`src/overlays/shared/`) — routines compiled from the same translation units as
  the matched files beside them.
- **Built-in translation-unit anchors:** densely packed matched 100.00 files in
  the 0x00589xxx–0x0058Dxxx run:
  - `func_L00_005891A8` (`src/overlays/shared/L00_005891A8.c`)
  - `func_L00_0058A5F0` (`src/overlays/shared/L00_0058A5F0.c`)
  - `func_L00_0058A778` (`src/overlays/shared/L00_0058A778.c`)
  - `func_L00_0058CAE0` (`src/overlays/shared/L00_0058CAE0.c`)
  - `func_L00_0058DFA0` (`src/overlays/shared/L00_0058DFA0.c`)
  - `func_L00_0058DFF8` (`src/overlays/shared/L00_0058DFF8.c`)

## Step-by-step workflow to discover & match these open neighbours

Work inside the **0x005891A8 – 0x0058DFF8** cluster first, instead of tackling
`func_L00_00500A74` cold with zero context.

1. **Inspect the matched anchor C files** (005891A8.c, 0058A5F0.c, 0058A778.c,
   0058CAE0.c). Open those `.c` files in `src/overlays/shared/` to immediately see:
   - Which subsystem / Moby class this address block belongs to.
   - The exact struct definitions, headers, and `/* cflags: ... */` already proven
     to compile byte-identically for this translation unit.
   - Any extern declarations for the unmatched functions right next to them
     (`func_L00_00589308`, `005895A8`, `005898E8`, `0058A6C8`, `0058A8A0`, etc.).

2. **Pull exact sizes & level-sharing counts from `config/overlay_functions.tsv`.**
   Because the table UI shows 0 for addr/size, check `config/overlay_functions.tsv`
   for 00589308 through 0058E040 to verify their exact byte sizes and confirm they
   share the same levels signature as `L00_005891A8` and `L00_0058A5F0`.

3. **Batch-claim 10–14 contiguous open functions between anchors.** Claim the open
   neighbours between 0x005891A8 and 0x0058DFF8 as a single subsystem commit —
   every struct layout and compiler flag you need is already sitting in the
   adjacent `.c` files:
   `func_L00_00589308`, `005895A8`, `005898E8`, `0058A6C8`, `0058A8A0`,
   `0058AEB0`, `0058B168`, `0058BC50`, `0058BF58`, `0058C058`, `0058C4D8`,
   `0058C740`.

4. **Cross-check against rac3-decomp (cross-port matcher).** Run the rac3
   signature matcher (`cross_port_rac3.py` / the workbench Cross-port tab) on
   0x00589308–0x0058E040 first; if this 0x0058xxxx Moby/engine block existed in
   *Up Your Arsenal*, several of those open slots will have 0.90–1.00 structural
   matches ready to port.

## Reminder

Follow the repo rules: claim via `tools/claims.py` before working, coordinate via
the function-reservation issue, only EXACT results go in `src/` (near misses to
`nonmatching/`), and batch ≥10 functions per commit.
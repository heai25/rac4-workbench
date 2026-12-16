# Ghidra RAC4 PAL tuning + 989snd sound catalog

Ghidra analysis assets for **Ratchet: Gladiator (SCES_532.85, PAL)** and the
shared **989snd** sound library, plus the findings from getting the PAL port to
boot.

## Files
| File | What it is |
|---|---|
| `Rac4PalCatalogImporter.java` | Ghidra (Java) script — renames the analyzed `main.elf` functions from rac4-decomp `config/pal/map.tsv` (`func_` names at main-image addresses) with a `snd_*` overlay for the 989snd library. |
| `Rac4NofuncProbe.java` | Ghidra script — categorizes catalog addresses that have no function at their start (inside-a-function / code / data). |
| `shared_989snd_rac4_catalog.tsv` | The shared 989snd sound functions: Deadlocked `989SND_INVENTORY.csv` names/addresses joined to rac4 PAL addresses via map.tsv `core.text`. |

## Prerequisites
- **ghidra-emotionengine-reloaded** extension (r5900 processor, MMI/VU0): install the Ghidra-12.2 asset from the `chaoticgd/ghidra-emotionengine-reloaded` releases page. (Headless Ghidra 12.2 has neither Jython nor PyGhidra enabled, so the importer is a Java GhidraScript.)
- rac4-decomp (`config/pal/map.tsv`) and the retail `baserom/pal/main.elf`.

## Workflow
1. Import `baserom/pal/main.elf` (r5900 via the EE extension) + run auto-analysis.
2. Run `Rac4PalCatalogImporter` (Script Manager) — renames ~5,246 functions (badaddr=0, so every map.tsv address resolves).
3. Optionally run `Rac4NofuncProbe` to see what the unnamed catalog addresses are.

## 989snd — shared sound library
Deadlocked and Gladiator share the 989snd driver at near-identical NTSC-U
addresses (rac4 PAL = US + a small offset). Highlights (DL/US → rac4 PAL):

| Function | DL/US | rac4 PAL | Note |
|---|---|---|---|
| `snd_GotReturns` | 0x158198 | 0x1581A8 | RPC-return pump |
| `snd_BankLoadFromEE` | 0x158400 | 0x158410 | bank load |
| `snd_SendCurrentBatch` | 0x158FF8 | 0x159008 | |
| `snd_SendIOPCommandAndWait` | 0x158A30 | — | no decompiled C (OpenRAC hand-wrote a native) |
| `snd_SendIOPCommandNoWait` | 0x158C60 | — | no decompiled C |
| `snd_GetDopplerPitchMod` | 0x159988 | — | no decompiled C |

Full list: `shared_989snd_rac4_catalog.tsv` (59 named functions, 56 mapped).

## Finding: the boot spin
With `snd_GotReturns` host-routed, the PAL port boots past the sound hang, but
then busy-spins after firing SIF RPCs to **unbound** clients (sound fn=42;
loader client `001aef00` fn=3). The 989snd driver binds sound→`0x123456` and
loader→`0x123457` at init (`func_004E0638`, stubbed in OpenRAC), and
`kernel.c`'s `sceSifCallRpc` only handles `0x123456`. The spin centers on the
unmapped `snd_SendIOPCommandAndWait`/`NoWait` natives — a completion-signaling
gap, not a missing bind.
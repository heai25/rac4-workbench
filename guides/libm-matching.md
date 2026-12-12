# libm in core_text — discovery and byte-exact matching

Sony linked libm.a statically into the main executable (core_text), so all libm
functions sit together in a contiguous address block. The implementations come
directly from Cygnus / Red Hat newlib libm (1.8.2 / 1.9.0 era) — the
single-precision float variants (sinf, cosf, atan2f, sqrtf, expf, logf, powf,
floorf, ceilf, fmodf) and their internal `__ieee754_*` / `__kernel_*` helpers,
distributed with Sony's PS2 ee-gcc SDK.

Because the source is standard open-source Red Hat / Cygnus newlib, you do NOT
need to guess the algorithm from scratch — getting byte-exact compilation means
matching Sony's exact library build settings.

## 1. Discover and identify all libm functions in core_text

1. **Locate the contiguous libm block in `config/functions.tsv`.** Scan around
   the libgcc / SDK region (0x0011xxxx–0x001Axxxx) for clusters of open functions
   containing single-precision float instructions (`add.s`, `mul.s`, `sub.s`,
   `div.s`, `sqrt.s`, `abs.s`, `mfc1`, `mtc1`) alongside IEEE-754
   bit-manipulation masks (0x7FFFFFFF, 0x80000000, 0x3F800000, 0x7F800000).

2. **Fingerprint specific math functions by `.rodata` IEEE-754 constants.**
   newlib libm functions rely on hardcoded IEEE-754 polynomial coefficients and
   range-reduction constants in `.rodata` (loaded via `lui` + `lwc1`/`lw`). Match
   the exact 32-bit hex float constants referenced by each open function against
   newlib's `libm/mathfp/` and `libm/math/` source trees:

   | IEEE-754 hex (.rodata) | Float value | newlib libm candidate(s) |
   |---|---|---|
   | 0x3FC90FDB / 0x40490FDB / 0x3EA2F983 | π/2, π, 1/π | sinf, cosf, tanf, __ieee754_rem_pio2f |
   | 0x3F317218 / 0x3FB8AA3B | ln(2), 1/ln(2) | expf, logf, log10f, powf |
   | 0x3E2AAAA9 / 0xBE2AAAA4 | ±1/6 (-1/3!) | __kernel_sinf (Taylor/minimax polynomial) |
   | 0x3D2AAAA5 / 0xBD2AAAA5 | ±1/24 (1/4!) | __kernel_cosf |
   | 0x3F490FDB / 0x4016CBE4 | π/4, 3π/4 | atanf, atan2f, asinf, acosf |
   | 0x4B000000 (8388608.0f) | 2^23 | rintf, floorf, ceilf, truncf |

3. **Map the internal call graph.** Public wrappers (sinf, cosf, atan2f, powf)
   are small (40B–160B) range-reduction functions that call larger internal
   routines (`__ieee754_rem_pio2f`, `__kernel_sinf`, `__kernel_cosf`,
   `__ieee754_atan2f`, `__ieee754_powf`). Identifying one wrapper immediately
   identifies its callees and callers.

## 2. Get libm functions byte-exact under ee-gcc

1. **Pull reference C from newlib (`libm/math/` & `libm/mathfp/`).** Check both
   `libm/math/` (Sun fdlibm-derived float routines: `sf_sin.c`, `sf_cos.c`,
   `ef_atan2.c`, `ef_sqrt.c`, `ef_pow.c`, `ef_exp.c`, `ef_log.c`, `sf_floor.c`,
   `sf_ceil.c`, `kf_sin.c`, `kf_cos.c`, `ef_rem_pio2.c`) and `libm/mathfp/`
   (`sf_sine.c`, `sf_atangent.c`, etc.). Sony's ps2sdk / ee-gcc shipped
   fdlibm-style `libm/math/` for most EE builds.

2. **Match newlib type-punning macros (GET_FLOAT_WORD / SET_FLOAT_WORD).** newlib
   accesses float bits through an `ieee_float_shape_type` union
   (`union { float value; u32 word; }`). **Critical detail:** using `*(u32*)&x`
   instead of newlib's exact union macro changes stack-slot spills (swc1/lw vs
   mfc1) and breaks byte-exactness immediately. Always use newlib's exact
   `GET_FLOAT_WORD(i, x)` and `SET_FLOAT_WORD(x, i)` macros from `fdlibm.h`.

3. **Check `/* cflags: ... */` specifically for libm.** Sony compiled libm.a
   separately from Insomniac's game code. Test:
   - `-O2` vs `-O1`
   - `-fno-builtin` (mandatory, so ee-gcc doesn't recursively optimize sqrtf/sinf
     calls back into themselves)
   - `-G0` (small-data threshold 0; libm `.rodata` constants are accessed via
     `lui`/`lwc1` rather than `$gp`-relative addressing)
   - `@divpad` if single-precision `div.s` (sqrt.s / div.s stall padding) appears
     in the retail disassembly.

4. **Watch out for hardware `sqrt.s` vs software `ef_sqrt.c`.** On the PS2 Emotion
   Engine, sqrtf is frequently a tiny hardware wrapper (`sqrt.s $f0, $f12` +
   `c.eq.s` NaN/negative check) rather than the full software fdlibm bit-shift
   loop. Check the function's byte size: ~24B–48B = hardware sqrt.s wrapper;
   >150B = software newlib.

## Starting a batch

Share the address range in `config/functions.tsv` where libm sits (or a snippet
of open functions + their `.rodata` float hex constants) and one disassembly dump
(a 60B–200B float function from that block). Fingerprint the exact newlib source
file and write the `fdlibm.h`-accurate C candidate to test with `try_func`.
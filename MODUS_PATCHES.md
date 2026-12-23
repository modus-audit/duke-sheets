# Modus viewer engine

## Negative-digit rounding precision (.7)

`ROUNDDOWN`, `ROUND`, `ROUNDUP`, and `TRUNC` now scale negative `num_digits` by dividing by a positive power of ten and multiplying back (`round_scaled`), avoiding reciprocal floating-point error (e.g. `60.0 / 1e-5 == 5999999.999999999`) that caused dependent `ROUNDDOWN` chains to drop an extra multiple.

## Lazy IF evaluation (.5)

IF evaluates its condition and only the selected branch. Blank template rows no longer fail on text arithmetic in an unused branch; errors in selected branches still propagate. Workbook regression coverage includes blank formula results and populated rows.

Based on upstream `wasm-v0.1.23` (`b30fff867622703f71edea6be16f20a2d4f96193`).

The Modus patches preserve built-in accounting formats 41–44 in both format registries and cancel floating-point reconciliation residue without rounding real differences or exact integer subtraction. External add-in callbacks and cached unresolved values now come from upstream.

The browser build leaves out the engine's `parallel` feature. Browser WebAssembly has no threads, so the rayon thread pool the engine builds at 5,000 or more formulas panicked into an `unreachable` trap and poisoned the workbook; without the feature every calculation takes the serial path.

Validate with `cargo test -p ssfmt -p duke-sheets-core` and `cargo test -p duke-sheets --test formula_evaluation`.

Build the browser package with `wasm-pack build bindings/wasm --target web --out-dir pkg --release`, then run `node bindings/wasm/package-modus.mjs` from a committed source revision. Copy the contents of `bindings/wasm/pkg` into a distribution branch and tag it `wasm-dist-0.1.23-modus.N` (next unused N). The generated manifest records the exact source commit. Never move an existing distribution tag.

The application-level regression suite in `peasebell/e2e/tests/xlsx` exercises the packaged WASM through both the main-thread and worker viewer paths.

## Certificate-trust rebuild (.4)

Rebuilt the existing browser engine with the October 2026 certificate-trust remediation applied to the source checkout. The release retains the accounting, reconciliation precision, and serial browser calculation patches; its WASM implementation is unchanged.

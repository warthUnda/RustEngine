---
description: Builds and tests the RustProject workspace using Cargo and reports success or failure.
---
# Workflow: Build Project with Cargo

## Steps
1. **Verify Cargo & Rust toolchain**: Run `cargo --version` and `rustc --version`. If not found, report that the Rust toolchain is not installed in `PATH` and suggest installing via `rustup`.
2. **Type-check & build the project**: Run from the project root (`C:\Users\Startklar\NewRustProject\RustProject`):
   ```powershell
   cargo check
   cargo build
   ```
   (Use `cargo build --release` when building an optimized binary or running performance benchmarks.)
3. **Run the test suite**:
   ```powershell
   cargo test
   ```
4. **Check the result**:
   - On success, confirm the binary compiled cleanly and report the exact `cargo test` pass/fail counts and any compiler warnings.
   - On failure, read the compiler/test output and report the exact file, line number, and root cause.
5. **Report**: Summarize the outcome (success, warnings, or exact errors) to the user.

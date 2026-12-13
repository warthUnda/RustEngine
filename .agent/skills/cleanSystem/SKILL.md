---
name: cleanSystem
description: Explicit slash-command skill (/cleanSystem). Parameterized tactical code-cleanup, dead-code elimination, defensive-bloat removal, and separation-of-concerns organization pipeline for any RustProject engine system. Accepts `system=<System>` (or `/cleanSystem <System>`) and audits, strips bloat, relocates misplaced logic, and verifies via `cargo test`. Never activate passively unless explicitly invoked via /cleanSystem.
---

# Tactical System Cleanup & Organization Pipeline (`/cleanSystem`)

## 1. Strict Invocation & Parameter Parsing

- **EXPLICIT SLASH-COMMAND ONLY:** Do **NOT** activate or run this skill automatically during normal feature work or bug fixing. Activate **only** when the user explicitly invokes `/cleanSystem`.
- **Required Parameter — `system`:**
  - Accept either positional syntax (`/cleanSystem renderer`, `/cleanSystem ecs,verticeTable`) or key-value syntax (`/cleanSystem system=renderer`, `/cleanSystem system=editor mode=audit`).
  - Resolve `<system>` to its directory under `src/coreSystems/systems/<System>`, `src/coreSystems/subSystems/<System>`, `src/editor/`, `src/Gui/`, `src/runTime/`, `src/configs/`, `src/types/`, or `src/windowsLibrary/`. If omitted, ask the user which system to clean.
- **Optional Parameter — `mode`:**
  - `mode=apply` (default): Audit, execute the tactical cleanup, update `<System>.md`, and verify with `cargo test`.
  - `mode=audit`: Run the tactical scan and present a categorized findings report with exact file links and line numbers without editing files.

---

## 2. Core Principles of Tactical Organization

Apply established refactoring and modular design principles strictly within the target `system` without changing external runtime behavior:

1. **Domain-Concern Folders Over Technical Grab-Bags (Separation of Concerns):**
   - Group files by *what concern they own* (e.g., `culling/`, `geometry/`, `rasterizer/`, `math/`, `levelData/`), **not** by generic technical catch-alls (`utils/`, `misc/`, `helpers/`).
   - Each concern folder exposes a focused `mod.rs` entrypoint so a linear pipeline orchestrator can read top-to-bottom.
   - Follow the **Rule of Least Surprise**: any function or module must live where a newcomer would immediately expect to find it.
2. **High Cohesion, Low Coupling:**
   - Keep data and the functions that manipulate it together.
   - Break *Inappropriate Intimacy* and cross-concern circular dependencies by moving misplaced functions to the module that owns the data they operate on.
3. **Pure Connectors — No "Hippy Helpers":**
   - Avoid multi-hop pass-through wrapper chains (`mod.rs` -> `frameHelper` -> `syncHelper` -> actual subsystem). Each subsystem exposes its own function directly to the flow connector.
4. **Behavior-Preserving Atomic Steps:**
   - Never mix tactical cleanup with new features or gameplay/editor behavior changes.
   - Preserve all `.agent/skills/code-formatting/SKILL.md` invariants (`<= 250` non-comment lines per `.rs` file, zero heap allocations on hot loops, canonical mutex lock order, zero compiler warnings).

---

## 3. Tactical Audit Checklist (6 Smell Categories)

Scan every `.rs` file inside the target `system` against all six tactical categories:

### 3.1 Dead Code & Orphaned Exports (Dead Code Elimination)
- Run a repo-wide reference-count scan across `src/` for every `pub fn`, `pub struct`, `pub const`, and `pub type` defined in `<system>`.
- Audit `#![allow(dead_code)]` / `#[allow(dead_code)]` attributes that may be masking genuinely unused items.
- Flag and remove:
  - Functions with **0 external callers** (or only called by other dead functions).
  - Entire legacy modules superseded by newer implementations.
  - Write-only struct fields (initialized and written, never read).
  - Unused `use` imports, dead type aliases, and unreferenced config constants in `src/configs/`.
- *Caution:* Verify `#[cfg(test)]` callers, `mod.rs` re-exports used by `editor/` or `Gui/`, and Win32 callback signatures before deleting.

### 3.2 Useless Defensive Programming
- Strip redundant guards on internal strongly-typed paths:
  - Redundant `if idx < slice.len()` checks already guaranteed by loop bounds or invariant slices.
  - Dead `unwrap_or` / fallback `else` branches on pre-initialized fixed-size ECS storage (`MAX_ENTITIES`) or infallible math.
  - Unused warn-once flags or unreachable `match` arms.
- **Preserve legitimate boundaries:** Keep explicit validation on user/UI inputs (`egui`), external file/level deserialization, Win32 FFI (`windowsLibrary/`), and `NaN`/non-finite float guards at projection/rasterization boundaries.

### 3.3 Middle Man, Speculative Generality & Leftover Probes
- **Middle Man:** Inline or remove 1-line pass-through wrappers that add indirection without encapsulating state or policy.
- **Speculative Generality (YAGNI):** Remove unused generic type parameters, unused trait abstractions, unused optional arguments, and hooks built "just in case."
- **Temporary Telemetry:** Delete leftover benchmark probes, `println!` / `eprintln!` / `dbg!` debug loops, and extra timing parameters that exist only for profiling.

### 3.4 Feature Envy, Misplaced Logic & Duplication
- **Feature Envy:** Move functions that primarily read/write another module's data or constants into the module that owns that data (*Move Method*).
- **Duplicated Logic:** Consolidate repeated math/validation blocks (e.g., identical projection or bounds helpers across sibling files) into one shared module helper.
- **Shotgun Surgery:** Pull scattered fragments of a single concern back into the owning concern's `mod.rs`.
- **Self-Defeating Work:** Flag per-frame forced rebuilds/re-allocations that invalidate caches or scratch buffers unnecessarily.

### 3.5 Redundant Native / Memory Work (Rust-Specific)
- Remove unnecessary `.clone()` or `.to_vec()` calls on hot paths where borrowing (`&[T]` / `&mut [T]`) suffices.
- Replace per-frame or per-triangle `Vec::new()` / `vec![...]` allocations inside hot loops with reusable scratch buffers (`clear()` + `push()`) or stack-allocated fixed arrays (`[T; N]`).
- Replace manual zero-fill loops on freshly allocated buffers with `slice.fill(...)` or `vec![0; n]`.
- Consolidate repeated lock/unlock churn on `ecsStorage` mutexes into single scoped locks per pass.

### 3.6 Control-Flow Clarity & File Size
- Flatten nested `if` / `match` pyramids (`> 2` levels) into early `return` / `continue` guard clauses or `let ... else` bindings.

---

## 4. Mandatory Execution Workflow

### Step 1: Automated Tactical Scan
Run read-only PowerShell scans over `<system>` and `src/`:
1. **Export reference count:** Extract every `pub fn`, `pub struct`, `pub const` in `<system>` and count occurrences across all `.rs` files in `src/`.
2. **Defensive & allocation scan:** Search `<system>` for `#[allow(dead_code)]`, `.clone()`, `.to_vec()`, `Vec::new()`, `println!`, `dbg!`, and `unwrap()`.
3. **Line-count & folder audit:** Check non-comment line counts (`<= 250`) and whether generic catch-all folders exist that should be folded into concern folders.

### Step 2: Categorize & Scope
- Group findings into the 6 categories from Section 3.
- If `mode=audit`, present the categorized report with clickable file links and stop.
- If `mode=apply`, commit to a concise `update_steps` checklist and execute atomically.

### Step 3: Atomic Cleanup & Relocation
1. Delete dead modules, unused exports, dead struct fields, and leftover telemetry probes.
2. Strip useless defensive checks and redundant allocations/clones.
3. Move misplaced functions/files into their owning concern folders and update all `mod` / `use` paths across `src/`.
4. Update `<System>.md` (if present) to reflect the cleaned layout and responsibilities.

### Step 4: Verification (Zero Regressions)
1. **Stale Reference Check:** Search all of `src/` for every deleted/moved module, function, field, and folder name — must return **0 hits**.
2. **Cargo Verification:** Run from `C:\Users\Startklar\NewRustProject\RustProject`:
   - `cargo check` (confirm 0 errors and no new warnings)
   - `cargo clippy --all-targets` (if installed)
   - `cargo test` (confirm **0 failures** and **0 runtime panics**)
3. Report a concise summary of removed bloat, relocated logic, and `cargo test` results.

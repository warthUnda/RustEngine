---
name: tdd
description: Enforces strict Test-Driven Development (TDD) across the RustProject codebase. Read before adding features, fixing bugs, or refactoring Rust systems.
---

# Test-Driven Development (TDD)

## 1. Scope: When Tests Are Required vs. Exempt

### Required (Write/Update Test First)
Every new feature, bug fix, optimization, or behavior-changing refactor in:
- `src/coreSystems/systems/` (`ecs`, `renderer`, `verticeTable`, `inputScripts`)
- `src/coreSystems/subSystems/` (`camera`)
- `src/editor/levelData/` and `src/editor/editorMain.rs`
- `src/runTime/` (`runTimeMain.rs`)
- `src/types/` and `src/configs/`

### Exempt (No Test Needed)
- Pure documentation (`*.md`), comment-only, or formatting-only changes that do not alter runtime behavior.
- Pure `egui` layout/cosmetic styling tweaks in `src/Gui/` or `src/editor/gui/` that contain no state, math, or projection logic.

---

## 2. Mandatory Workflow (Red -> Green -> Refactor)

1. **Red — Write or Update a Failing Test First**
   - Add or update a unit test inside the target module's `#[cfg(test)] mod tests` block (or an integration test in `tests/`).
   - Write assertions against the **real** target function/struct that fail (or do not yet compile) before editing production code.
   - Run `cargo test` to confirm the new test fails for the expected reason.
   - **Do not write or modify production code in `src/` until the failing test is written.**

2. **Green — Implement Minimal Production Code**
   - Write the minimal, zero-allocation production code required to satisfy the new assertions without breaking existing tests.
   - Follow `.agent/skills/code-formatting/SKILL.md` rules (`<= 250` non-comment lines, flat guard clauses, canonical mutex lock order, zero compiler warnings).

3. **Verify & Refactor**
   - Run `cargo test` (and `cargo clippy --all-targets` / `cargo fmt --check` when available).
   - Confirm **0 test failures** and **0 compiler warnings**.

---

## 3. Test Placement Map

| Target Domain | Test Location | Existing Coverage |
| :--- | :--- | :--- |
| Renderer (projection, rasterizer, ECS draw) | `src/coreSystems/systems/renderer/` `#[cfg(test)]` | `rendererLibrary.rs` |
| Static Meshes & Shape Table | `src/coreSystems/systems/verticeTable/` `#[cfg(test)]` | `verticeData.rs`, `verticeTable.rs` |
| Editor Frame & Level Applier | `src/editor/` `#[cfg(test)]` | `editorMain.rs`, `levelApplier.rs` |
| Runtime Simulation | `src/runTime/` `#[cfg(test)]` | `runTimeMain.rs` |
| GUI Framebuffer Conversion | `src/Gui/` `#[cfg(test)]` | `app.rs` |

---

## 4. Strict Test Authoring Rules

### 1. Test Real Modules — Never Duplicate Production Logic
- Always import and call the actual production functions/structs via `use super::*;`.
- Keep testable logic separated from Win32 `HWND` or `egui::Ui` handles so it can be unit-tested headlessly via `cargo test`.

### 2. Isolate Global `ecsStorage` & `levelStorage` State
- `cargo test` executes tests in parallel across threads by default.
- Any test that reads or mutates global `ecsStorage` or `levelStorage` **MUST**:
  1. Acquire `let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK.lock().unwrap();` at the start of the test.
  2. Clean up every entity slot or level part it created/modified before returning (e.g., `positionComponent::remove(id)`, `settingComponent::clear(id)`, `levelStorage::clear()`).

### 3. Verify Invariants & Edge Cases
- Include boundary checks where relevant: empty slices, zero/extreme viewport dimensions, near-plane clipping, depth ordering (near vs. far), backface culling, and invalid/out-of-range IDs.

### 4. Red-Squiggle Rule
- Any compiler error, borrow-checker error, unused variable warning, or Clippy warning in production or test code is a **real bug**. Fix it immediately before finishing.

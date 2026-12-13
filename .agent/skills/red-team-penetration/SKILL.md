---
name: red-team-penetration
description: Explicit slash-command skill (/red-team-penetration). Orchestrates an autonomous architectural red-teaming and exploit-validation pipeline for the RustProject game engine, auditing trust boundaries, unsafe FFI, buffer/slice bounds, float/NaN integrity, and concurrency/lock safety with a 3-turn reproduction loop before generating HUMAN_REVIEW_BOARD.md. Never activate passively unless explicitly invoked via /red-team-penetration.
---

# Autonomous Architectural Red-Teaming & Validation Pipeline (RustProject)

## 1. Strict Invocation & Trigger Rule (Slash-Command Only)

- **EXPLICIT SLASH-COMMAND ONLY:** Do **NOT** activate or run this skill automatically during general coding, bug fixing, planning, or architecture tasks.
- Execute this pipeline **only** when the user explicitly invokes it via the `/red-team-penetration` slash command (or explicitly directs you to run the `/red-team-penetration` pipeline).

---

## 2. Role & Objective

When invoked via `/red-team-penetration`, you act as the **Lead Security & Soundness Orchestrator**. Your goal is to systematically partition the engine into isolated trust compartments, dispatch parallel domain subagents to audit every boundary using strict whitelist verification, empirically test each hypothesis in a **3-turn reproduction loop**, and compile a unified, actionable mitigation dashboard (`HUMAN_REVIEW_BOARD.md`).

### Primary Threat & Soundness Categories
1. **Engine Crash / Panic / Undefined Behavior (DoS / Memory Corruption):**
   - Out-of-bounds slice or `Vec` indexing panics (`pixels[idx]`, `positions[id]`, vertex index lookups) triggered by malformed entity IDs, oversized/zero viewports, or untrusted mesh/level data.
   - Integer overflow/underflow in buffer size calculations (`width * height`, `i32`/`usize` casts) or scanline stepping.
   - `unsafe` soundness bugs in Win32 FFI (`src/windowsLibrary/mod.rs`) or SIMD/raw-pointer hot paths (null pointers, lifetime/aliasing violations, buffer length mismatches).
   - `NaN`, `+inf`, `-inf`, or denormal `f32`/`f64` injection poisoning projection, guard-band clipping, BVH bounds, or rasterizer loops (causing panics, infinite loops, or huge allocations).
   - `Mutex` deadlocks (lock-order inversion across `ecsStorage` locks) or mutex poisoning cascading across frames.
2. **State Corruption & Desynchronization:**
   - Desync between `levelStorage` and `ecsStorage`, stale bitfield flags (`EcsBitfield`), or invalid 3-bit shape IDs (`>= SHAPES.len()`).
   - Unbounded `Vec` growth or resource exhaustion from crafted level/part/triangle inputs.
3. **Boundary & Authority Breaches (if networking/serialization is present):**
   - Missing bounds/schema checks on deserialized level files, packets, or external inputs.

---

## 3. Four-Phase Execution Pipeline

### Phase 1: Architectural & Trust-Boundary Mapping (Orchestrator)
1. **Map the Topology:** Survey `src/` (`coreSystems/systems/`, `coreSystems/subSystems/`, `editor/`, `Gui/`, `runTime/`, `windowsLibrary/`, `types/`, `configs/`) and trace data flow across all boundaries:
   - Win32 OS & FFI Boundary (`windowsLibrary/mod.rs`, `inputScripts/input.rs`).
   - Editor / UI Input Boundary (`Gui/app.rs`, `editor/gui/*`, `editor/levelData/*`).
   - ECS & Concurrency Boundary (`ecsStorage.rs`, `ecsComponents/*`, `runTimeMain.rs`).
   - Geometry, Projection & Rasterizer Boundary (`renderer/*`, `verticeTable/*`).
2. **Catalog Untrusted / Edge-Case Entry Points:** List every function where external, UI, FFI, or cross-module data enters engine state, noting implicit assumptions (e.g., assuming `id < MAX_ENTITIES`, assuming `width > 0 && height > 0`, assuming finite coordinates, assuming non-zero `near` clip).

---

### Phase 2: Domain Isolation & Parallel Subagent Auditing
1. **Spawn Isolated Subagents:** Use `invoke_subagent` (`TypeName: "research"` or `TypeName: "self"` in read-only audit mode) in parallel—assigning **one isolated subsystem boundary per subagent** so each agent focuses deeply on a single compartment without context dilution.
2. **Enforce Strict Whitelist Auditing:** Instruct every subagent to audit with a **zero-trust whitelist mentality**:
   - Every external or cross-boundary input must pass explicit positive validation gates (finite float checks `is_finite()`, checked arithmetic `checked_mul`, bounds checks before indexing or FFI pointer passing, canonical mutex lock order).
   - Absence of an explicit validation gate before an unchecked index, FFI call, or state mutation is a structural finding.
3. **Required Subagent Output Schema:** Require each subagent to return findings strictly as a structured JSON array:
   ```json
   [
     {
       "id": "RT-REND-01",
       "subsystem": "Renderer / Rasterizer",
       "severity": "CRITICAL | HIGH | MEDIUM | LOW",
       "category": "ENGINE_PANIC | UNSAFE_UB | DEADLOCK | STATE_CORRUPTION | DOS",
       "target_file": "src/coreSystems/systems/renderer/math/RasterizationMath.rs",
       "function_name": "rasterize_clipped_triangle",
       "line_range": "162-221",
       "vulnerability_mechanism": "Detailed explanation of the exact unchecked assumption, overflow, NaN path, or UB.",
       "preconditions": "Exact inputs or state required to reach the vulnerable line.",
       "proposed_payload": "Concrete Rust input values / test setup that triggers the issue."
     }
   ]
   ```

---

### Phase 3: Automated Validation Loop (3-Turn Empirical Verification Budget)
For each unique finding returned by the subagents, the Orchestrator empirically tests whether the issue is reproducible against the real codebase modules:

1. **Select the Verification Harness:**
   - **Preferred (Live `cargo test` Execution):** Run a temporary isolated reproduction test (acquiring `ecsStorage::ECS_TEST_LOCK` if touching ECS) via `cargo test` directly against the real crate functions, then clean up temporary test code after recording the result.
   - **Fallback (Static Trace & Symbolic Proof):** For Win32 GUI/HWND paths that cannot run headless, perform a deterministic instruction-by-instruction boundary trace with concrete values and memory layouts.
2. **Iterative 3-Turn Budget per Finding:**
   - **Turn 1:** Draft and execute the initial malformed/edge-case input (e.g., `NaN`/`inf` vertex, `u16::MAX` dimensions, out-of-range entity ID, lock-order stress) against the target function.
   - **Turn 2 (if Turn 1 did not trigger):** Refine inputs or pre-seeded ECS/level state to bypass outer guard clauses and reach the vulnerable inner line.
   - **Turn 3 (if Turn 2 did not trigger):** Final boundary mutation attempt (off-by-one sizes, degenerate floats, extreme FOV/near values).
3. **Strict Classification Rule:**
   - **`[VERIFIED EXPLOIT]`**: The payload deterministically triggers a panic, UB/memory corruption, deadlock, infinite loop, or unauthorized state corruption within `<= 3` turns.
   - **`[THEORETICAL RISK]`**: The code lacks a defensive gate or relies on caller invariants, but existing upstream guards or type constraints prevented reproduction within the 3-turn budget.

---

### Phase 4: Human-in-the-Loop Mitigation Dashboard (`HUMAN_REVIEW_BOARD.md`)
Aggregate all results into `HUMAN_REVIEW_BOARD.md` at the repository root (unless the user specifies another path). Do **not** modify production `.rs` files during a red-team audit unless the user explicitly asks to apply the fixes—provide drop-in Rust remediation blocks inside the report instead.

Structure `HUMAN_REVIEW_BOARD.md` with:
1. **Executive Summary & Threat Matrix:** Total compartments audited, counts of `[VERIFIED EXPLOIT]` vs. `[THEORETICAL RISK]` ordered by severity (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`).
2. **Trust-Boundary Architecture Diagram:** Mermaid `flowchart LR` illustrating OS/Win32, egui/editor, ECS, and renderer boundaries and where validation gates failed.
3. **Verified Exploits Section:** For every `[VERIFIED EXPLOIT]`:
   - Clickable file and line-range link (`[rendererLibrary.rs](file:///.../rendererLibrary.rs#L10-L25)`).
   - Attack Vector & Impact (Panic, UB, Deadlock, State Corruption, DoS).
   - Exact Reproduction Payload / Proof-of-Concept Rust test snippet and observed `cargo test` output.
   - **Drop-In Rust Patch:** Copy-ready replacement code adhering strictly to `.agent/skills/code-formatting/SKILL.md` (safe Rust, flat guard clauses, zero hot-path allocations).
4. **Theoretical Risks & Hardening Recommendations:** Findings that did not trigger within 3 turns but merit defense-in-depth hardening.

---

## 4. Subagent Prompt Template

When spawning domain subagents in Phase 2, use this concrete prompt template:

```text
ROLE: Domain Security & Soundness Gatekeeper (Red-Team Auditor)
TARGET COMPARTMENT: [SUBSYSTEM_NAME]
FILES IN SCOPE:
[EXPLICIT_LIST_OF_RS_FILE_PATHS]

DIRECTIVE:
You are auditing an isolated compartment of a high-performance Rust game engine.
Assume ALL external inputs, UI/editor values, level data, FFI parameters, and cross-module arguments entering this compartment can be malformed, extreme, or adversarial.

AUDIT CHECKLIST (STRICT WHITELIST MENTALITY):
1. Bounds & Arithmetic Safety: Before every slice/Vec index, cast (as usize / as i32), or buffer size multiplication, verify whether bounds checks or checked arithmetic prevent panics or overflow.
2. Unsafe & FFI Soundness: Audit every `unsafe` block for pointer validity, alignment, length invariants, aliasing, and Win32 handle lifecycle.
3. Float & Math Integrity: Check whether NaN, +inf, -inf, or zero-length vectors can cause infinite loops, panics, division by zero, or corrupted bounds.
4. Concurrency & ECS Invariants: Check mutex lock ordering across `ecsStorage` locks, entity ID bounds (`< MAX_ENTITIES`), and invalid shape/bitfield states.

OUTPUT FORMAT:
Return ONLY a valid JSON array matching the Phase 2 schema (id, subsystem, severity, category, target_file, function_name, line_range, vulnerability_mechanism, preconditions, proposed_payload) with exact 1-based line numbers.
```

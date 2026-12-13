---
description: Analyzes a Rust module and documents it as a dedicated AI skill inside .agent/skills/.
---
# Workflow: Map Rust Module to Skill

This workflow analyzes a specific `.rs` module (or system folder) and documents it as a dedicated AI skill inside `.agent/skills/` so future AI agents can understand and work with it without needing to re-read and analyze the entire source file from scratch.

## Steps

1. **Identify the Target Module**:
   - Locate the `.rs` file or system directory specified by the user's argument or mention.
   - If the path is relative or just a module name, locate it under `C:\Users\Startklar\NewRustProject\RustProject\src\` first.

2. **Ingest and Analyze the Module**:
   - Read the target `.rs` file(s) (using `read_file`, or `compact-reader` if running as Gemini 4 Carbon).
   - Break down the module into its key components:
     - Public entry points (`pub fn`, `pub struct`, `pub trait`, re-exports in `mod.rs`).
     - State & storage it reads/mutates (e.g., `ecsStorage`, `levelStorage`, `FrameBuffers`, `Camera`).
     - Key logic blocks, math/algorithms, helper functions, and crate/internal dependencies.
     - Side effects and invariants (e.g., mutex lock ordering, `unsafe` Win32 FFI contracts, allocation behavior).

3. **Generate/Update the Skill File**:
   - Create a new directory under `.agent/skills/` named after the module (e.g., `.agent/skills/renderer-mechanics/` for `src/coreSystems/systems/renderer/`).
   - Create a `SKILL.md` file in that directory using this template:

     ```markdown
     ---
     name: [module-name]-mechanics
     description: Architectural map and logic breakdown of the [ModuleName] module. Read this to understand how it handles [core responsibility] and coordinates with other RustProject systems.
     ---
     # [ModuleName] Mechanics Map

     ## Overview
     [Brief summary of what the module does and why it exists.]

     ## Key Public Entry Points
     - **`[pub_fn_or_type]`**: [Signature, purpose, and return values/effects]

     ## Core Logic & Internal Helpers
     - **`[helper_fn]`**: [Purpose, algorithm, and performance notes]

     ## State, Locks & Dependencies
     - **State Tracked**: [e.g., `ecsStorage::position`, `FrameBuffers`, `LEVEL_PARTS`]
     - **Locking / Safety**: [e.g., canonical mutex lock order, `unsafe` invariants]
     - **Dependencies**: [e.g., `verticeTable`, `types::Geometry`, `wide`]

     ## Important Gotchas
     - [Highlight any non-obvious behavior, coordinate conventions, edge cases, or performance notes]
     ```

4. **Confirm Completion**:
   - Notify the user that the skill has been created/updated and is ready for future models to use.

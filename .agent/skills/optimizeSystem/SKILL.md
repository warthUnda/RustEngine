---
name: optimizeSystem
description: Explicit slash-command skill (/optimizeSystem). Parameterized, empirically-driven microarchitectural and parallelism optimization pipeline for RustProject engine systems. Enforces --release benchmarking, hardware-aware optimization audits (cache, pipeline, SIMD, memory bus), timing and parallel worker balance checks, and strict architectural/maintainability guardrails. Never activate passively unless explicitly invoked via /optimizeSystem.
---

# Empirical System Optimization Pipeline (`/optimizeSystem`)

## 1. Strict Invocation & Parameter Parsing

- **EXPLICIT SLASH-COMMAND ONLY:** Do **NOT** activate or run this skill automatically during normal feature work, bug fixing, or refactoring. Activate **only** when the user explicitly invokes `/optimizeSystem`.
- **Supported Parameters:** Parse any parameters attached after `/optimizeSystem` (accepting either `key=value` syntax or natural language, e.g., `/optimizeSystem renderer for 20m`, `/optimizeSystem system=ecs duration=15m focus=simd`):
  - **`systems` / target(s):** Which subsystem(s) or module path(s) to optimize (e.g., `renderer`, `ecs`, `verticeTable`, `runTime`, `Gui`, or `all`). If omitted, ask the user or profile the active frame loop first to identify the single hottest bottleneck.
  - **`duration` / budget:** How long or how many optimization cycles to run (e.g., `15m`, `30m`, `5 passes`). Respect the user's time/iteration budget: track elapsed wall-clock time or pass count and wrap up cleanly (re-verifying `cargo test` and stripping temporary timing prints) before exceeding it.
  - **`focus` (optional):** Specific goal if provided (e.g., `parallelism`, `simd`, `frame-time`, `p99`, `cache`, `memory`). Default: holistic frame-time + parallel load-balance optimization.

---

## 2. Non-Negotiable Architectural & Maintainability Guardrails

Before touching a single line of code, internalize these engineering boundaries:

1. **Never Sacrifice Architecture for Minimal Gains:**
   - **Do NOT** destroy clean module boundaries or introduce pervasive `unsafe` pointer soup merely because it is *theoretically* faster.
   - Maintainability, readability, debuggability, and safety are first-class requirements.
2. **Evidence-Gated Complexity Threshold:**
   - Only introduce low-level microarchitectural or SIMD optimizations on **empirically proven hot paths** that consume meaningful frame time.
   - If an optimization yields only marginal gains (e.g., within measurement noise or `< 5%` on a hot path / `< 0.1 ms` per frame) while degrading readability, modularity, or safety, **reject and revert it**.
3. **Respect Codebase Standards:**
   - Follow `.agent/skills/code-formatting/SKILL.md` (`<= 250` non-comment lines per `.rs` file, zero heap allocations in hot loops, intact ECS SoA layout and canonical lock order, isolated `unsafe` with `// SAFETY:` comments).
   - Never break determinism or visual/simulation correctness to chase speed.

---

## 3. Mandatory Pre-Flight Setup (Release Mode & Uncapped Timing)

Before taking any baseline measurement or running benchmarks:

1. **Always benchmark in `--release` mode:**
   - Run `cargo test --release -- --nocapture` (for deterministic micro/frame benchmarks) or `cargo run --release` (for live editor/viewport runs).
   - **Why:** Debug builds disable LLVM inlining, auto-vectorization, and bounds-check elision, completely distorting hot-path profiles.
2. **Isolate CPU Frame Time from VSync / GUI Present:**
   - Measure pure CPU work (`step_editor_frame`, `drawEcs`, `drawTriangles`, `simulate_step`) directly with `std::time::Instant` rather than relying on VSync-capped wall FPS.
3. Record exact build profile, resolution (`configs::renderConfigs::width x height`), and scene/entity count in your report.

---

## 4. Hardware & Microarchitecture Optimization Checklist

Audit hot paths in the target system(s) against **all three** hardware failure categories below (adapted to Rust, LLVM, `wide` SIMD, and multi-threading):

### 4.1 Memory Hierarchy & Cache Subsystem Failures
- **Cache Line Misalignment & Strided Access:**
  - CPUs fetch memory in **64-byte cache lines**. Scanning memory vertically or with wide non-contiguous strides wastes memory bandwidth.
  - *In Rust:* Iterate contiguously along the fastest-varying memory axis (row-major framebuffer/z-buffer slices, contiguous SoA ECS slices, tiled `32×32` local buffers that stay resident in L1 cache).
- **Cache Line Bouncing & False Sharing:**
  - In multi-threaded workloads (`std::thread::scope`, band workers), if two threads write to adjacent fields or array slots on the same 64-byte cache line, cores repeatedly invalidate each other's L1 caches.
  - *In Rust:* Partition output buffers into disjoint tile/row slices (`chunks_mut` / `split_at_mut`) and align per-worker stats/scratch structs with `#[repr(align(64))]`.
- **Hardware Prefetcher Stalling:**
  - Erratic pointer-chasing (`Vec<Box<T>>`, linked lists, random indirections) blinds the prefetcher.
  - *In Rust:* Keep hot traversal structures flat (`Vec<T>` by value, flat BVH node arrays, packed triangle streams).
- **TLB (Translation Lookaside Buffer) Misses:**
  - Fragmented heap allocations scatter working sets across many OS pages.
  - *In Rust:* Pre-allocate and reuse contiguous `Vec` slabs across frames (`clear()` without reallocating).

### 4.2 Instruction Pipeline & Execution Engine Blindspots
- **Data Hazards & RAW (Read-After-Write) Stalls:**
  - Tight serial dependency chains starve superscalar execution ports.
  - *In Rust:* Break dependency chains with independent accumulators or 4-wide/8-wide SIMD lanes (`wide::f32x4` / `wide::f32x8`).
- **Branch Misprediction & Conditional Execution:**
  - A mispredicted branch flushes the CPU pipeline (~15–20 cycles).
  - *In Rust:* Replace unpredictable inner-loop branches with branchless math (`f32::min`/`max`, bitmasks, `wide` SIMD `cmp_gt` + `blend`) while keeping predictable early-out guard clauses (frustum cull, backface cull, Early-Z tile reject).
- **Micro-op Cache Eviction:**
  - Overly bloated or over-unrolled inner loops overflow the CPU uop cache.
  - *In Rust:* Keep hot inner loops compact and let LLVM unroll/vectorize cleanly; verify with benchmarks before manually unrolling.
- **Denormal (Subnormal) Float Penalties:**
  - Subnormal `f32`/`f64` values can incur severe hardware microcode penalties.
  - *In Rust:* Flush tiny near-zero values to exact `0.0` in iterative physics/damping/interpolation loops (`if v.abs() < 1e-12 { v = 0.0; }`).
- **Explicit SIMD (`wide` crate):**
  - `Cargo.toml` already includes `wide = "0.7"`. Use `f32x4` / `f32x8` / `u32x4` for horizontal pixel/z-buffer fills, edge evaluation, and batch vertex transforms where profiling proves a win.

### 4.3 Memory Subsystem & Bus Bottlenecks
- **Load-Store Forwarding Stalls:**
  - Mixing access widths on overlapping addresses stalls store-to-load forwarding. Keep read/write widths and alignments consistent.
- **Store Buffer Saturation:**
  - Accumulate intermediate math in registers; write back to pixel/z-buffers only when depth tests pass or via contiguous SIMD stores.
- **Bounds-Check & Invariant Hoisting:**
  - Hoist loop-invariant lengths, slices, focal lengths, and strides outside loops. Use slice sub-ranges (`&mut row[x0..=x1]`) or `.chunks_exact_mut(...)` so LLVM proves bounds once and eliminates per-pixel bounds checks in safe Rust.

---

## 5. Empirical Verification & Profiling Loop

Never rely on theoretical intuition alone. Every hypothesis **must** be empirically tested:

### Step 1: Instrument & Baseline (`--release`)
1. Write or run a reproducible `--release` benchmark test (using `std::time::Instant` over steady-state warmup + measured frames, e.g. 60–200 frames) covering the target system(s):
   - **System Speed Telemetry:** Report `AvgMs`, `MinMs`, `MaxMs`, and `P95Ms` (or per-stage breakdown) plus item/work count (entities, triangles, tiles, pixels).
   - **Parallelism Balance Telemetry (for multi-threaded passes):** Report per-worker execution times (`W1..WN`), work units per worker, and **`SkewRatio = MaxMs / AvgMs`**.
   - **System Usefulness Check:** Measure culling rejection rate, Early-Z skip rate, or cache hit rate to verify an optimization pays for its own overhead.
2. Record the **Baseline Metrics** before making any code changes.

### Step 2: Diagnose & Check Parallelism Evenness
Analyze the measured output:
- **Is the system actually a bottleneck?** Target the stage consuming the largest share of CPU time.
- **Is a pass paying for itself?** If a helper pass costs more time than it saves downstream, simplify, gate, or remove it.
- **Is parallelism even?** Target **`SkewRatio <= 1.15`**. If `SkewRatio > 1.20`, diagnose and rebalance work partitioning (e.g., cost-weighted tile/Y-band splits) while preserving cache locality.

### Step 3: Iterative Optimize -> Run -> Measure -> Decide Loop
Repeat within the user's `duration` / pass budget:
1. **Formulate ONE focused hypothesis** tied to Section 4 or parallelism balance, verifying it obeys Section 2.
2. **Implement the change** cleanly (respecting the 250-line cap and Rust standards).
3. **Run the `--release` benchmark** under the identical workload as the baseline.
4. **Evaluate empirically:**
   - **Keep** if it delivers a clear, repeatable speedup (or meaningfully improves parallel balance / tail latency) without harming architecture or safety.
   - **Revert immediately** if performance is unchanged, regressed, noisy, or if complexity outweighs a tiny gain.

### Step 4: Cleanup & Verification
1. Remove all temporary diagnostic `println!` / timing instrumentation once measurements are finalized (unless the user asked to keep benchmarks).
2. Run `cargo test` and `cargo test --release` to confirm **0 test failures** and zero runtime panics.
3. Report results clearly to the user:
   - **Benchmark Configuration:** Build profile (`--release`), resolution, scene/entity count.
   - **Before vs. After Table:** Exact `AvgMs`, `MaxMs`, `SkewRatio`, and `%` improvement.
   - **Kept Changes:** Concise summary with clickable file links explaining *why* each change worked (citing the hardware/parallelism mechanism).
   - **Rejected / Reverted Ideas:** Briefly note any hypothesis that failed empirical testing or was rejected to protect architecture/maintainability.

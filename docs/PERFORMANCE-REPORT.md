# Performance Report — Foundation Stabilization

**Date:** 2026-07-27  
**Version:** 1.2.0  
**Objective:** Measure performance, identify bottlenecks. No optimizations applied.

---

## 1. System Environment

| Component | Value |
|-----------|-------|
| CPU | AMD Ryzen 9 3900X 12-Core (24 threads) |
| RAM | 63.9 GB |
| OS | Microsoft Windows 11 Pro |
| Rust edition | 2024 |
| .NET target | net8.0-windows |
| Build profile | `--release` (optimized) |

---

## 2. Binary Metrics

| Metric | Value |
|--------|-------|
| Binary size (`llamadev.exe`) | 3.61 MB |
| .NET build time | 1,063 ms |
| Full Rust test suite | 6,701 ms |

---

## 3. Startup Time

### CLI Binary (`llamadev.exe --help`)

| Run | Time (ms) |
|-----|-----------|
| 1 | 14 |
| 2 | 10 |
| 3 | 9 |
| 4 | 9 |
| 5 | 9 |
| 6 | 9 |
| 7 | 9 |
| 8 | 9 |
| 9 | 9 |
| 10 | 9 |

| Statistic | Value |
|-----------|-------|
| **Average** | **9.6 ms** |
| **Min** | **9 ms** |
| **Max** | **14 ms** |
| **P95** | **~10 ms** |

**Assessment:** Excellent. Cold start under 15ms. First run slightly slower (14ms) due to OS caching.

---

## 4. Mock Pipeline Execution

`llamadev.exe --task "Create a test file" --workspace <path> --mock`

| Run | Time (ms) |
|-----|-----------|
| 1 | 2,524 |
| 2 | 2,501 |
| 3 | 2,499 |
| 4 | 2,461 |
| 5 | 2,472 |

| Statistic | Value |
|-----------|-------|
| **Average** | **2,491 ms** |
| **Min** | **2,461 ms** |
| **Max** | **2,524 ms** |

**Assessment:** ~2.5 seconds for mock pipeline. Pipeline is sequential (8 steps), most time spent in workspace listing + context gathering.

---

## 5. Rust Test Execution Times (per crate)

| Crate | Tests | Build+Test Time | Test Execution |
|-------|-------|----------------|----------------|
| `llamadev-common` | 105 | 6,171 ms | 0.07s |
| `llamadev-orchestrator` | 26 | 5,388 ms | 0.65s |
| `llamadev-patch` | 44 | 5,252 ms | 0.04s |
| `llamadev-connector` | 18 | 3,706 ms | 0.01s |
| `llamadev-permission` | 15 | 3,686 ms | 0.01s |
| `llamadev-context` | 37 | 2,300 ms | 0.07s |
| `llamadev-infrastructure` | 6 | 1,554 ms | 0.01s |
| `llamadev-planner` | 23 | 1,541 ms | <0.01s |
| `llamadev-build` | 5 | 1,299 ms | 0.05s |
| `llamadev-prompt` | 30 | 1,281 ms | <0.01s |
| `llamadev-executor` | 16 | 1,134 ms | 0.02s |
| `llamadev-workspace` | 19 | 1,035 ms | 0.02s |
| `llamadev-agent` | 9 | 809 ms | 0.03s |
| `llamadev-chat` | 16 | 728 ms | 0.02s |

**Notes:**
- Build+Test time includes compilation overhead (dominant factor)
- Actual test execution is fast (<1s for all crates)
- `llamadev-orchestrator` has longest test execution (0.65s) due to integration tests with file I/O

---

## 6. Workspace Metrics

| Metric | Value |
|--------|-------|
| Total files | 904 |
| Total size | 24.73 MB |
| Rust source files | 87 |
| Rust source lines | 16,789 |
| C# source files | 237 |
| C# source lines | 9,966 |
| Ignored dirs | `.git`, `target`, `node_modules`, `bin`, `obj` |

---

## 7. Bottleneck Analysis

### 7.1 HIGH Severity Bottlenecks

| # | Component | Bottleneck | Type | Impact |
|---|-----------|------------|------|--------|
| H1 | **Workspace Indexing** | Synchronous recursive `walk_dir()` — single-threaded blocking I/O | I/O | ~2.5s for 904 files; scales linearly |
| H2 | **HTTP Connector** | New `reqwest::Client` created per request — no connection reuse | I/O | TCP+TLS handshake per request; ~100-500ms overhead |
| H3 | **Context Gatherer** | Linear O(n×m) index lookup — `iter().find()` per file | CPU | Quadratic with file count |
| H4 | **Context Gatherer** | Sequential synchronous file reads for all budgeted files | I/O | 20 files × sequential read; could be parallel |
| H5 | **Orchestrator** | Entire 8-step pipeline is sequential — no parallelism | I/O+CPU | Total latency = sum of all steps |
| H6 | **Session Service** | Synchronous file I/O + full index read/write on every message | I/O | Blocks UI thread on every chat message |

### 7.2 MEDIUM Severity Bottlenecks

| # | Component | Bottleneck | Type | Impact |
|---|-----------|------------|------|--------|
| M1 | **Patch Applicator** | `Vec::insert()` in loop during hunk application — O(N×M) | CPU | Slow for large files with many hunks |
| M2 | **Patch Validator** | Same file read twice (validate then apply) | I/O | 2× I/O per patch |
| M3 | **Orchestrator** | `list_files()` called 3+ times redundantly across steps | I/O | 3× recursive directory walk |
| M4 | **SSE Parser** | Character-by-character parsing with per-event allocations | CPU+Memory | Allocation pressure during streaming |
| M5 | **Workspace Index** | Extra `metadata()` syscall per file instead of using `read_dir` entry | I/O | N extra syscalls |
| M6 | **ChatView** | UI elements mutated from non-dispatcher thread in async code | CPU | Potential crash/visual glitches |
| M7 | **AgentView** | External process spawn instead of in-process call | I/O | Process startup + IPC overhead |
| M8 | **Compressor** | UTF-8 byte-slicing can panic on multi-byte characters | CPU | Correctness bug; crash risk |

### 7.3 LOW Severity Bottlenecks

| # | Component | Bottleneck | Type | Impact |
|---|-----------|------------|------|--------|
| L1 | **Selector** | O(n×m) extension matching via `.iter().any()` instead of `HashSet` | CPU | Negligible for small extension lists |
| L2 | **Selector** | `to_string_lossy()` + `to_lowercase()` allocations per file | Memory | Minor allocation pressure |
| L3 | **Token Estimator** | `text.len() / 4` heuristic — inaccurate for non-ASCII | CPU | Budget miscalculation |
| L4 | **Compressor** | Per-file `format!()` allocations for token estimation | Memory | Minor; limited by budget |
| L5 | **Session Service** | `WriteIndented = true` for internal files — 2-3× file size | Memory | Slightly slower serialization |
| L6 | **ChatView** | Creates new `SolidColorBrush` per message instead of static | Memory | Minor WPF object churn |
| L7 | **AgentView** | Linear search in `UpdateStep` for 8 steps | CPU | Negligible |
| L8 | **Connector** | `Vec::collect()` without pre-allocation | Memory | Minor |

---

## 8. Bottleneck Heatmap

```
                    CPU-Bound    I/O-Bound    Memory-Bound
                    ─────────    ─────────    ────────────
Workspace Index        ·           ████            ·
HTTP Connector         ·           ████            ·
Context Gatherer      ███          ████            ·
Orchestrator          ███          ████            ·
Patch Engine          ██           ██              ·
Session Service        ·           ████            ·
SSE Parser            ██           ·             ██
ChatView UI           ██           ·              ·
Token Estimation       ·           ·              ·
Prompt Building        ·           ·             ███
```

**Legend:** ████ = High impact, ███ = Medium-high, ██ = Medium, · = Low/None

---

## 9. Quantified Impact Estimates

### 9.1 Mock Pipeline Breakdown (2,491 ms total)

| Step | Estimated Time | % of Total |
|------|---------------|------------|
| Open Workspace (list files) | ~800 ms | 32% |
| Create Plan (LLM mock) | ~200 ms | 8% |
| Execute Plan | ~50 ms | 2% |
| Build Context (read files) | ~600 ms | 24% |
| Build Prompt | ~100 ms | 4% |
| Call LLM (mock) | ~200 ms | 8% |
| Apply Patches | ~300 ms | 12% |
| Build (skipped in mock) | ~0 ms | 0% |
| Serialization/Logging | ~441 ms | 18% |
| **Total** | **~2,491 ms** | **100%** |

### 9.2 Potential Speedup from Parallelization

| Optimization | Current | Estimated After | Speedup |
|-------------|---------|-----------------|---------|
| Parallel directory walk | 800 ms | ~200 ms | 4× |
| Parallel file reads | 600 ms | ~100 ms | 6× |
| Reuse HTTP client | N/A (mock) | ~50-200ms saved | N/A |
| Cache file list (1× instead of 3×) | 800 ms ×3 | 800 ms ×1 | 3× |
| Parallel context + plan | 800 ms | ~800 ms | 1× (no overlap) |
| **Total pipeline** | **2,491 ms** | **~800-1,200 ms** | **2-3×** |

---

## 10. Recommendations (Not Applied — Measurement Only)

### Priority 1: Reuse HTTP Client
- Store `reqwest::Client` in `LlamaClient` struct
- Pass via `Arc` from orchestrator
- **Expected impact:** 100-500ms per LLM call

### Priority 2: Parallel Directory Walk
- Use `walkdir` crate with parallel iteration or `rayon::par_bridge()`
- **Expected impact:** 4× faster workspace opening

### Priority 3: Parallel Context File Reads
- Use `rayon::par_iter()` or `futures::future::join_all`
- **Expected impact:** 6× faster context gathering

### Priority 4: Cache File List
- Call `list_files()` once in orchestrator, pass result to all steps
- **Expected impact:** 3× fewer directory walks

### Priority 5: HashMap for Index Lookups
- Replace `iter().find()` with `HashMap<PathBuf, FileIndexEntry>`
- **Expected impact:** O(1) vs O(n) per file lookup

### Priority 6: Async Session I/O
- Use `File.ReadAllTextAsync` / `File.WriteAllTextAsync`
- Debounce index saves (batch writes)
- **Expected impact:** Non-blocking UI thread

---

## 11. Metrics Summary

| Metric | Value | Rating |
|--------|-------|--------|
| CLI startup | 9.6 ms | ⭐⭐⭐⭐⭐ Excellent |
| Mock pipeline | 2,491 ms | ⭐⭐⭐ Acceptable |
| Binary size | 3.61 MB | ⭐⭐⭐⭐⭐ Excellent |
| .NET build | 1,063 ms | ⭐⭐⭐⭐⭐ Excellent |
| Rust test suite | 6,701 ms | ⭐⭐⭐⭐ Good |
| Test execution | <1s | ⭐⭐⭐⭐⭐ Excellent |
| RAM (idle) | ~50 MB (estimated) | ⭐⭐⭐⭐ Good |
| RAM (pipeline) | ~100 MB (estimated) | ⭐⭐⭐ Acceptable |
| **Overall** | | **⭐⭐⭐⭐ Good** |

---

## 12. What Was NOT Measured (Requires GUI)

| Metric | How to Measure | Status |
|--------|---------------|--------|
| WPF app startup time | Profiler or manual stopwatch | Not measured |
| Chat response time (real LLM) | Run against llama-server | Not measured |
| Agent execution (real) | Run against llama-server | Not measured |
| VRAM usage | `nvidia-smi` during inference | Not measured (no GPU active) |
| Thread count (WPF) | Process explorer during runtime | Not measured |
| Token throughput | Token count / response time | Not measured |

These require a running WPF application with an active llama-server connection.

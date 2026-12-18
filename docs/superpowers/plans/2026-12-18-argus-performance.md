# Argus Performance Work Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Measure Argus across representative usage, then optimize only a demonstrated bottleneck without regressing other important scenarios.

**Architecture:** Reuse Argus's release builder, window probe, fixtures, and scenario suites. Preserve a pre-change executable as the control, use alternating release A/B runs for any measured candidate, and choose source changes only after inspecting baseline evidence.

**Tech Stack:** Rust 2024, Cargo release profile, Node.js scripts, Windows.Graphics.Capture window probe.

**Spec:** `docs/superpowers/specs/2026-12-18-argus-performance-rustexplorer-theme-design.md`

## Global Constraints

- “无用”仅指能够证明不可达、未使用且不是公共接口、兼容路径、设置或构建发布必需项的代码。
- 改变图表绘制、帧调度、缓存或采样频率时，必须以窗口探针和 `perf-ab.mjs` 前后对照。
- 性能结论来自发行构建的至少三组成对 A/B；关键场景的改善方向一致，幅度高于测量噪声，且没有关键场景的显著回退。
- 主要目标指标的改善须达到 5% 且高于测量噪声；其他关键指标不得出现超过 5% 且方向一致的回退。
- 机器负载或帧率不匹配的样本不计入结论。
- 任何会移除功能或兼容行为的改动必须暂停，并另行征求用户同意。
- 不添加需要管理员权限、驱动或特权服务的新能力。

## Review Focus

- Visible interactive work at different display refresh rates — compare matched-frame-rate results and frame-interval P95.
- New process/sample updates while scrolling — exercise `process-scroll` and `high-speed-scroll` with streamed fixtures.
- Hidden/minimized windows and tray — compare CPU per second and memory using `tray-monitors`.
- Long-duration page churn and chart cache retention — run `page-churn` or existing memory scenarios where a proposed change affects retained resources.
- Startup and first visible frame — separate renderer/shader startup from steady-state samples.

---

### Task 1: Capture the release baseline

**Files:**
- Read: `docs/development/performance.md`
- Read: `tools/window-probe/AGENTS.md`
- Read: `tools/window-probe/scenarios/`
- Output: `target/native-validation/argus-baseline/`

**Interfaces:**
- Consumes: Current `main` release executable and the checked-in fixtures/scenarios.
- Produces: Baseline executable copy and probe results used by Task 2 and later A/B work.

- [ ] **Step 1: Build the release app and capture probe**

Run: `node scripts/build.mjs`
Expected: `target/release/argus.exe` builds successfully.

- [ ] **Step 2: Preserve the unmodified executable and build the capture probe**

Run: `New-Item -ItemType Directory -Force target/native-validation/argus-baseline; Copy-Item target/release/argus.exe target/native-validation/argus-baseline/argus.exe; cargo build --release -p argus-window-probe --features capture`
Expected: The baseline executable and release probe exist before any product-code edits.

- [ ] **Step 3: Measure the default release stages**

Run: `node scripts/perf-native.mjs argus-baseline target/native-validation/argus-baseline/argus.exe`
Expected: Results are written beneath `target/native-validation/` and include CPU, GPU, memory, frame-rate, and frame-interval fields where available.

- [ ] **Step 4: Measure the streamed process-scroll scenario**

Run: `node scripts/perf-native.mjs argus-baseline-process-scroll target/native-validation/argus-baseline/argus.exe --scenario tools/window-probe/scenarios/process-scroll.json --fixture tools/window-probe/fixtures/desktop.json --stream-fixture`
Expected: The scenario completes with a valid `results.json`; no test instance becomes foreground.

- [ ] **Step 5: Measure the streamed high-speed-scroll scenario**

Run: `node scripts/perf-native.mjs argus-baseline-high-speed target/native-validation/argus-baseline/argus.exe --scenario tools/window-probe/scenarios/high-speed-scroll.json --fixture tools/window-probe/fixtures/desktop.json --stream-fixture`
Expected: The scenario completes with a valid `results.json`; frame-rate-mismatched pairs are not used in later conclusions.

- [ ] **Step 6: Measure tray and page-churn resource scenarios**

Run: `node scripts/perf-native.mjs argus-baseline-tray target/native-validation/argus-baseline/argus.exe --scenario tools/window-probe/scenarios/tray-monitors.json --history; node scripts/perf-native.mjs argus-baseline-churn target/native-validation/argus-baseline/argus.exe --scenario tools/window-probe/scenarios/page-churn.json --history`
Expected: Both results record stage timing, CPU, and memory, with no system-setting changes or unowned test data left behind.

### Task 2: Select a measured optimization target

**Files:**
- Read: `target/native-validation/argus-baseline/`
- Read: `docs/development/performance.md`
- Read: `docs/development/performance/frame-trace.md`
- Read: `docs/development/performance/scenarios.md`

**Interfaces:**
- Consumes: Task 1's baseline executable and machine-specific probe results.
- Produces: A source-level hotspot hypothesis tied to named scenarios, a primary metric, and any affected guard metrics.

- [ ] **Step 1: Compare candidate bottlenecks against the relevant stage markers**

Review the baseline's JSON fields and diagnostics; do not infer a code bottleneck from one aggregate CPU or FPS value.
Expected: The chosen hotspot is attributable to a repeatable, user-visible cost and a relevant existing code path.

- [ ] **Step 2: Reject unsupported or noisy candidates**

Exclude candidates whose signal changes direction across runs, whose frame rates do not match, or whose measured effect is within the observed noise.
Expected: Either one defensible hotspot remains, or the evidence explicitly shows that a safe optimization target cannot yet be selected.

### Task 3: Optimize the evidence-backed hotspot

**Files:**
- Modify: Only the source and directly coupled tests identified by Task 2.
- Test: The nearest existing test module for the selected behavior.
- Read before editing: The affected directory's `AGENTS.md`.

**Interfaces:**
- Consumes: Task 2's hotspot, primary metric, scenarios, and guard metrics.
- Produces: One minimal implementation change and a regression test that fails if the identified behavior returns.

- [ ] **Step 1: Add a regression test for the measured behavior**

Name and assertions are selected from the exact hotspot identified by Task 2; cover its measured input and one relevant boundary case.
Expected: The test fails against the old implementation for the specific defect or avoidable work, not because of timing noise.

- [ ] **Step 2: Run the focused regression test**

Run the narrowest Cargo test target named by the selected module.
Expected: The new test fails for the expected reason while existing focused tests remain unchanged.

- [ ] **Step 3: Implement one evidence-backed optimization**

Change only the smallest code path that removes the measured work; preserve its sampling timestamp, unknown/pause, privacy, and compatibility semantics.
Expected: The change is isolated enough to attribute its performance result to this implementation.

- [ ] **Step 4: Run focused formatting, tests, and compile validation**

Run: `cargo fmt --all --check` and the focused test from Step 2.
Expected: Formatting and relevant tests pass.

### Task 4: Verify candidate against baseline

**Files:**
- Read: `target/native-validation/argus-baseline/`
- Output: `target/native-validation/argus-performance-ab/`

**Interfaces:**
- Consumes: The preserved baseline executable, candidate release executable, and the same scenarios and fixtures as Task 1.
- Produces: At least three alternating release A/B pairs and a summary for each affected scenario.

- [ ] **Step 1: Build the candidate release executable**

Run: `node scripts/build.mjs`
Expected: `target/release/argus.exe` contains the candidate change.

- [ ] **Step 2: Run three paired default release measurements**

Run: `node scripts/perf-ab.mjs argus-performance-default target/native-validation/argus-baseline/argus.exe target/release/argus.exe --pairs 3`
Expected: `summary.json` reports paired medians, ranges, and direction agreement.

- [ ] **Step 3: Repeat paired measurements for each affected scenario**

Use the exact Task 1 scenario and fixture arguments after `--` in `perf-ab.mjs`.
Expected: The selected primary metric improves by at least 5%, exceeds measured noise, and does not cause a consistent greater-than-5% regression in a guard metric; otherwise reject or revise the code change.

- [ ] **Step 4: Run relevant UI smoke or stress validation**

Use the existing test suite for the affected rendering, sampling, or resource path.
Expected: No correctness, retained-rendering, memory-lifetime, or hidden-window regressions.


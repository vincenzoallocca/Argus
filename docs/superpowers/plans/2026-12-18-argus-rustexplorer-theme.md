# Argus RustExplorer Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Adapt Argus's light and dark semantic themes to RustExplorer's navy, porcelain, cobalt, Bahnschrift, and flat-surface visual identity without changing task-manager features or data semantics.

**Architecture:** Change the existing semantic theme tokens and font-family configuration in `resources/theme.json`; keep RustExplorer-specific file-manager components out of Argus. Use the existing theme application, palette cache, and isolated UI probe to verify the visual changes.

**Tech Stack:** Rust 2024, GPUI Kit, `resources/theme.json`, Node UI probe scripts, checked-in desktop fixture.

**Spec:** `docs/superpowers/specs/2026-12-18-argus-performance-rustexplorer-theme-design.md`

## Global Constraints

- “无用”仅指能够证明不可达、未使用且不是公共接口、兼容路径、设置或构建发布必需项的代码。
- 将 RustExplorer 的色彩和材质关系映射到 Argus 现有的语义主题，而不复制文件管理器专有的路由条、文件树或窗格组件。
- CPU、内存、磁盘、网络、GPU、电池、温度、警告、进程分组与热度继续使用 Argus 各自稳定的语义色。
- 保留用户已有的主题模式、强调色、字体和缩放选择；RustExplorer 的钴蓝作为默认强调色。
- 保持 WCAG 文本对比度检查、文字审计、浅色与深色主题、语言回退和缩放覆盖。
- 改变主题、字体、透明度或布局时，使用不激活的隔离测试实例捕获 Argus 自身窗口；不得捕获整个桌面或将测试窗口置于前台。
- 不升级或新增依赖，除非已证明现有实现无法满足要求并经批准。

## Review Focus

- Light and dark themes — check both modes for colors, text contrast, selections, controls, and semantic chart colors.
- User-selected accent, font, and scaling — verify customization still overrides the defaults after applying the theme.
- Chinese, Japanese, and Korean text — check that Bahnschrift's fallback preserves complete glyph coverage and layout.
- Narrow and high-DPI windows — verify headings, navigation, process table and controls remain unclipped at the documented scales.
- Windows backdrop and opaque test mode — verify the selected solid surface does not expose unexpected transparency or cause contrast drift.

---

### Task 1: Set the semantic RustExplorer palette and fonts

**Files:**
- Modify: `resources/theme.json`
- Test: `src-gpui/src/frontend/theme.rs` (existing `#[cfg(test)]` module)
- Read: `src-gpui/AGENTS.md`

**Interfaces:**
- Consumes: `theme::design()`, existing semantic token names, and existing `FontRole` customization.
- Produces: RustExplorer-matched light/dark values through the current token keys; no new setting keys or theme schema.

- [ ] **Step 1: Add token and font assertions**

In the existing theme test module, add `theme_defaults_match_rust_explorer_palette` asserting light values `accent=#1E5BC6`, `ink=#1B2233`, `window-bg=#F6F5F1`, and dark values `accent=#8DB2F7`, `window-bg=#0F1626`; add `font_fallbacks_start_with_bahnschrift` asserting the sans and display lists start with `Bahnschrift` and then include `Segoe UI Variable`/`Segoe UI`.
Expected: The tests fail against the current theme values.

- [ ] **Step 2: Run the focused theme test**

Run: `cargo test -p argus --lib frontend::theme::tests`
Expected: The new assertions fail on the old palette and font stacks.

- [ ] **Step 3: Update light and dark semantic values**

Edit existing entries in `resources/theme.json`; keep all existing keys and use RustExplorer palette values where the semantic role matches. Preserve distinct Argus resource-series, heat, warning, danger, and group-color tokens.
Expected: The two default themes use porcelain/navy/cobalt and night/navy/light-blue surfaces without conflating data-series colors.

- [ ] **Step 4: Update default font-family stacks**

Set the first sans and display family to `Bahnschrift`, followed by the installed-family fallbacks `Segoe UI Variable Text`, `Segoe UI`, and existing locale-aware fallback entries. Keep mono and tooltip stacks unchanged.
Expected: A missing Bahnschrift falls back cleanly; saved user font choices and CJK fallbacks remain active.

- [ ] **Step 5: Run theme tests and resource lint**

Run: `cargo test -p argus --lib frontend::theme::tests` and `corepack pnpm lint`
Expected: Focused theme tests and Biome resource validation pass.

### Task 2: Apply solid surfaces and verify the full window

**Files:**
- Modify only if required by captured evidence: `src-gpui/src/frontend/theme.rs`, `src-gpui/src/frontend/dialogs/scrim.rs`, or the existing platform backdrop path.
- Verify: existing UI smoke and screenshot scripts; do not add a one-off test control.

**Interfaces:**
- Consumes: Task 1's theme tokens and the existing `--opaque-window`, `--theme`, and fixture controls.
- Produces: A complete visual verification result for the task-manager window, dialogs, tables and charts in both themes.

- [ ] **Step 1: Build the development app and isolated window probe**

Run: `cargo build -p argus --bin argus; cargo build --release -p argus-window-probe --features capture`
Expected: Both commands complete without editing system configuration or opening an interactive production instance.

- [ ] **Step 2: Capture light/dark and narrow-window smoke results**

Run: `node scripts/ui-smoke.mjs argus-rustexplorer-theme-smoke --executable target/debug/argus.exe --fixture tools/window-probe/fixtures/desktop.json; node scripts/ui-shots.mjs argus-rustexplorer-theme-nav tools/window-probe/steps/nav-icons.json --executable target/debug/argus.exe --fixture tools/window-probe/fixtures/desktop.json --theme dark`
Expected: UI smoke completes, then `nav-icons.json` verifies dark and light navigation screenshots at narrow sizes and 150% UI scale.

- [ ] **Step 3: Inspect text, contrast, clipping and fallback evidence**

Review generated `findings.json`, `results.json`, screenshots and diagnostics under `target/native-validation/argus-rustexplorer-theme/`.
Expected: No new text clipping, blank surfaces, failed contrast assertions, unexpected backdrop transparency, or missing-font/CJK regressions.

- [ ] **Step 4: Fix only observed visual defects and rerun affected checks**

Use the documented isolated screenshot/step runner at the exact failing scale, locale, theme, or layout; keep all existing Argus controls and chart semantics.
Expected: The affected screenshots and audits pass without broadening audit allowances or disabling Mica/opacity checks to hide a failure.

### Task 3: Run file-scoped verification

**Files:**
- Verify: `resources/theme.json`
- Verify: `src-gpui/src/frontend/theme.rs`

**Interfaces:**
- Consumes: The final theme and the evidence from Tasks 1–2.
- Produces: Repository verification results scoped to the edited files.

- [ ] **Step 1: Run the repository's file-scoped verifier**

Run: `corepack pnpm verify resources/theme.json src-gpui/src/frontend/theme.rs`
Expected: The resource structure, relevant Rust checks, theme tests, and required portability checks pass.

- [ ] **Step 2: Review the final diff**

Run: `git diff --check; git status --short; git diff -- resources/theme.json src-gpui/src/frontend/theme.rs`
Expected: The change is limited to theme behavior, focused tests, and any directly required visual correction.


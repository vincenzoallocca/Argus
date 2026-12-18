<div align="center">

<img src="resources/logo.svg" width="112" height="112" alt="Argus logo">

# Argus (Optimized & Ad-Free Fork)

**A faster, stripped-down, zero-nag fork of [Ray-lea/Argus](https://github.com/Ray-lea/Argus) — a native Rust Windows Task Manager**

[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20(x64%20%C2%B7%20ARM64)-0078D4)](#system-requirements)
[![License](https://img.shields.io/badge/license-AGPL--3.0--or--later-A42E2B?logo=gnu&logoColor=white)](LICENSE)

[Speed vs. Windows Task Manager](#faster-than-windows-task-manager) · [Fork Optimizations](#fork-optimizations-vs-upstream-argus) · [Removed Bloat & Nags](#removed-bloat--anti-user-friendly-ui) · [Build from Source](#build-from-source)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screenshot-en-dark.png">
  <img src="docs/images/screenshot-en-light.png" alt="The Argus Processes page with apps sorted by name and live resource charts above the list.">
</picture>

<br>

Argus queries Windows native APIs directly in Rust with a GPU-accelerated GPUI Kit interface that updates charts smoothly at the display's refresh rate.

This fork builds on [Ray-lea/Argus](https://github.com/Ray-lea/Argus) (`AGPL-3.0-or-later`) with targeted hot-path performance optimizations, dead-code removal, and zero ads, sponsors, star nags, or promotional popups.

> **Note:** Argus replaces **Windows Task Manager (`Taskmgr.exe`)**, not File Explorer (`explorer.exe`).

## Faster than Windows Task Manager

Measurements below compare Argus against Windows' built-in Task Manager (`Taskmgr.exe`), reporting median latency from mouse click (or process launch for cold start) until the window displays the complete target view:

| Operation | Idle PC: Argus | Idle PC: Task Manager | Busy PC: Argus | Busy PC: Task Manager |
| --- | --- | --- | --- | --- |
| Processes → CPU performance | **30 ms** | 204 ms | **70 ms** | 604 ms |
| CPU performance → Processes | **33 ms** | 236 ms | **88 ms** | 441 ms |
| Services → Processes | **28 ms** | 159 ms | **86 ms** | 293 ms |
| Processes → Services | **29 ms** | 127 ms | **78 ms** | 302 ms |
| Sort by PID | **52 ms** | 871 ms | **73 ms** | 2550 ms |
| Select another row | **28 ms** | 251 ms | **71 ms** | 4858 ms |
| Cold start | **739 ms** | 2970 ms | **1015 ms** | 6215 ms |
| Reopen while running | **192 ms** | 616 ms | **339 ms** | 1332 ms |
| Restore from minimized | **177 ms** | 253 ms | **117 ms** | 1246 ms |

- **Page switching, sorting & selection:** Argus stays under **90 ms** on both PCs. Windows Task Manager takes **127–871 ms** when idle (**4–17× slower**) and **2.5–4.9 seconds** when sorting or selecting under load.
- **Cold start:** **4× faster** on an idle PC and **6× faster** on a busy PC.
- **Reopen from tray / minimized:** **3.2–3.9× faster** than Task Manager.

*Source & test conditions ([upstream benchmark data](docs/start/comparison.md) / [`website/src/data/windows-interaction.json`](website/src/data/windows-interaction.json)):* Windows 11 26H2, upstream Argus release build `0.8.0+1736` vs. built-in Task Manager, both elevated, 1240×800 DIP client area. Idle PC: AMD Ryzen 9 9950X (3840×2160, 150%, 165 Hz, ~12% CPU). Busy PC: Intel Core i5-13500HX (3200×1800, 125%, 100 Hz, ~76% CPU). Each page switch/start/restore measured 6×; sort/selection measured 12×.

### Feature comparison

| | Argus | Windows Task Manager |
| --- | --- | --- |
| Resource history | 30 days by default; inspect busiest processes at any past moment | Last 60 seconds only |
| Hardware sensors | CPU temperature (optional kernel sensor), power, disk health & SMART | No CPU temperature or disk health |
| Network & file locks | Connections, ports, disconnect IPv4 TCP, drag-and-drop file lock lookup | Requires Resource Monitor |
| Services & startup | Start/stop/restart/delete services, change startup type, detect invalid startup items | Basic controls only |
| Resource leaks | Flags suspected handle / leftover process leaks | None |
| Ads / nags (this fork) | None | None |

## Fork Optimizations vs. Upstream Argus

Compared against upstream `cb23ea30` on the same machine using alternating 3-pair A/B runs (`scripts/perf-ab.mjs`, `--profile quick`, `--no-capture`, performance cores only):

| Metric | Workload | Upstream (`cb23ea30`) | This Fork | Change (3 pairs) |
| --- | --- | --- | --- | --- |
| `timelineUs` (cumulative) | `high-speed-scroll` | 20,002–20,531 µs | **14,124–14,545 µs** | **−28.0% to −31.2%** (3/3 faster) |
| `timelineUs` (cumulative) | Live `fluid` (`processes`→`performance`→`logical`) | 7,703–8,892 µs | **5,524–7,401 µs** | **−6.4% to −37.9%** (3/3 faster) |
| `backgroundGroupUs` (cumulative) | Live `fluid` | 22,329–28,239 µs | **20,485–23,968 µs** | **−1.5% to −25.8%** (3/3 faster) |

*Note on methodology:* `draw P50 ms` and `Mcycles/s` on `quick` builds were essentially flat (within ±1–3% noise on `high-speed-scroll`), and release-profile A/B numbers for this fork have not been separately captured yet.

### What was optimized

- **Timeline (`crates/argus-view-logic/src/model/timeline.rs`):** Zero-allocation `KeyRef`/`AsKeyRef` borrow lookups for `SeriesKey`, stack-allocated `format_identity` (`[u8; 40]`) in `push_usage`, removed redundant linear scans.
- **Collation (`crates/argus-view-logic/src/collation.rs`):** `Keys::compare_cached` compares cached sort keys under read lock without cloning `Arc` `SortKey`s.
- **App keys & process rows (`app_keys.rs`, `process_rows.rs`):** Pre-sized `by_pid`, single-allocation `prefixed_lowercase`, flattened `Row::place_under` sibling buffer, inline `Members::One(u32)` for single-process apps, static section label matching.
- **Collector & metadata (`crates/argus-core/src/collector.rs`, `meta.rs`):** Reusable `busy_gpus` and sorted `app_pids` buffers (eliminating per-sample `HashSet` allocations), early check before cloning `unknown_adapters`, `gpu_engines.reserve`, zero-alloc `AppKey` borrow lookup, slice `eq_ignore_ascii_case` in `is_remote_path`.
- **UI lists & tables (`lists.rs`, `history/table.rs`, `tables/body.rs`, `tables/cell_text.rs`):** Precomputed `Owner::name_lower`, hoisted numeric search term parsing, zero-alloc `OptPort` `Display` wrapper, in-place `HistoryTable` cache comparison, packed `TableBody::Frame::columns`, guarded `needs_mask` in `prepaint`, removed duplicate per-cell content mask in `paint`.

## Removed Bloat & Anti-User-Friendly UI

- Deleted the **daily GitHub star nag popup** (`src-gpui/src/frontend/star.rs`), its settings toggle, toast ticker, sparkles overlay, test controls, and probe step.
- Stripped the **portable download nag toast** from `src-gpui/src/frontend/portable.rs` (kept only `Desktop::portable()` detection).
- Deleted the **About page community/promo links block** (`src-gpui/src/frontend/pages/about/community.rs`) and its dead `OpenCommunity` / `OpenChannel` command chain.
- Removed **sponsor banners, promotional badges, and star-history widgets** from the READMEs.
- Removed dead code (`frontend/gpu_usage.rs`, unused `COLUMN_FILTER` / `WidthSource` re-exports, dead `admin::follow_layout_once`), and gated test-only `BoundedWorker::spawn_with_limits` behind `#[cfg(test)]`.

## System Requirements

- **OS:** Windows 10 22H2 (build 19045) or later, including Windows 11 (x64 and ARM64)
- **Graphics:** DirectX 11-capable GPU and driver

## Build from Source

Prerequisites:

- Rust `stable-x86_64-pc-windows-msvc` or `stable-aarch64-pc-windows-msvc` (1.100.0+)
- Node.js 24.24.0+ / 26.15.0+ and pnpm 12.29.0
- Visual Studio Build Tools ("Desktop development with C++" workload)

```powershell
.\start.bat           # development mode
.\start.bat build     # release build -> target\release\argus.exe
node scripts/build.mjs --quick --skip-helpers   # fast iteration build
```

## Verification

Unit tests passing in this fork:

- `argus-view-logic`: 307 passed, 0 failed
- `argus-core`: 755 passed, 0 failed (27 ignored)
- `argus-app`: 188 passed, 0 failed (11 ignored)
- `argus` (`src-gpui`): 611 passed, 0 failed (18 ignored)
- `scripts/tests/verify.test.mjs`: 15 passed, 0 failed

## Documentation & Upstream

- Upstream project: [Ray-lea/Argus](https://github.com/Ray-lea/Argus)
- Additional language READMEs: [`readme/`](readme/)
- Full docs: [`docs-en/`](docs-en/) · [`docs/`](docs/)
- Third-party notices: [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt)

## License

Argus and this fork are free software licensed under the [GNU Affero General Public License v3.0 or later](LICENSE) (`AGPL-3.0-or-later`).

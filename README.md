<div align="center">

<img src="resources/logo.svg" width="88" height="88" alt="Argus">

# Argus

Fast. Native. Zero-BS Windows Task Manager.

An optimized, ad-free, zero-nag fork of **[Ray-lea/Argus](https://github.com/Ray-lea/Argus)** by **[vincenzoallocca](https://github.com/vincenzoallocca)** ([vincenzoallocca.dev](https://vincenzoallocca.dev)) — built in Rust on top of GPUI Kit, replacing bloated default Windows Task Manager (`Taskmgr.exe`) with instant response times and smooth refresh-rate-locked graphs.

![Windows 10/11](https://img.shields.io/badge/Windows-10%20%2F%2011%20(x64%20%C2%B7%20ARM64)-0078D4?style=flat-square)
![Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI-2f81f7?style=flat-square)
![No Ads](https://img.shields.io/badge/Ads%20%2F%20Nags-None-3fb950?style=flat-square)
![License](https://img.shields.io/badge/License-AGPL--3.0--or--later-6e7681?style=flat-square)

<br>

**[Speed vs. Task Manager](#-faster-than-windows-task-manager)** · **[Fork Benchmarks](#-this-fork-vs-upstream-argus)** · **[Screenshot](#-interface)** · **[What Was Cut](#-stripped-clean)** · **[Build](#-build)**

</div>

---

## ⚡ Faster Than Windows Task Manager

> Replaces **`Taskmgr.exe`** (Windows Task Manager), not File Explorer (`explorer.exe`).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/benchmark-vs-taskmgr-dark.svg">
    <img src="docs/images/benchmark-vs-taskmgr-light.svg" alt="Bar chart comparing Argus vs Windows Task Manager latency on Idle and Busy PCs" width="100%">
  </picture>
</p>

| Headline | Idle PC | Busy PC (~76% CPU) |
| --- | ---: | ---: |
| **Sorting by PID** | **16.7× faster** (`52 ms` vs `871 ms`) | **34.7× faster** (`73 ms` vs `2,550 ms`) |
| **Selecting another row** | **9.1× faster** (`28 ms` vs `251 ms`) | **68.1× faster** (`71 ms` vs `4,858 ms`) |
| **Switching pages** | **4.4–7.1× faster** (`28–33 ms` vs `127–236 ms`) | **3.4–8.6× faster** (`70–88 ms` vs `293–604 ms`) |
| **Cold start** | **4.0× faster** (`739 ms` vs `2,970 ms`) | **6.1× faster** (`1,015 ms` vs `6,215 ms`) |
| **Reopen from tray** | **3.2× faster** (`192 ms` vs `616 ms`) | **3.9× faster** (`339 ms` vs `1,332 ms`) |
| **Restore minimized** | **1.4× faster** (`177 ms` vs `253 ms`) | **10.6× faster** (`117 ms` vs `1,246 ms`) |

<details>
<summary><b>Test conditions &amp; methodology</b></summary>

- **Data source:** [`website/src/data/windows-interaction.json`](website/src/data/windows-interaction.json) (upstream release `0.8.0+1736` vs. Windows 11 26H2 built-in `Taskmgr.exe`).
- **Idle PC:** AMD Ryzen 9 9950X · 94 GiB RAM · RTX 4080 SUPER · 3840×2160 @ 150%, 165 Hz (~11.5% median CPU load).
- **Busy PC:** Intel Core i5-13500HX · 96 GiB RAM · RTX 4060 Laptop · 3200×1800 @ 125%, 100 Hz (~76.2% median CPU load).
- **Measurement:** QPC timestamp from mouse click / `CreateProcess` / restore until the matching Windows Graphics Capture frame displays the complete target view (1240×800 DIP, administrator, dark theme, 6–12 trials per operation).

</details>

---

## 🚀 This Fork vs. Upstream Argus

Hot-path allocation and lookup fixes measured against upstream `cb23ea30` on the same machine (**3 alternating A/B pairs**, performance cores only):

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/benchmark-fork-ab-dark.svg">
    <img src="docs/images/benchmark-fork-ab-light.svg" alt="Bar chart comparing this fork vs upstream Argus hot-path CPU timings" width="100%">
  </picture>
</p>

| Metric | Upstream (`cb23ea30`) | This Fork | Delta (3 pairs) |
| --- | ---: | ---: | --- |
| `timelineUs` · fast scroll | `20,002–20,531 µs` | **`14,124–14,545 µs`** | **−28.0% to −31.2%** (3/3 faster) |
| `timelineUs` · live `fluid` | `7,703–8,892 µs` | **`5,524–7,401 µs`** | **−6.4% to −37.9%** (3/3 faster) |
| `backgroundGroupUs` · live `fluid` | `22,329–28,239 µs` | **`20,485–23,968 µs`** | **−1.5% to −25.8%** (3/3 faster) |

<sub>Measured with <code>scripts/perf-ab.mjs</code> using <code>--profile quick --no-capture</code>. Overall <code>draw P50 ms</code> and <code>Mcycles/s</code> stayed flat within ±1–3% noise on <code>quick</code> builds; the release builds are compared below.</sub>

### Size and memory

This build (upstream v0.9.2 merged) against the previous fork release `v0.9.1-fork.2`:

| Metric | `v0.9.1-fork.2` | This build | Change |
| --- | ---: | ---: | --- |
| `argus.exe` | `60.0 MB` | **`38.3 MB`** | **−36%** |
| Installer | `15.1 MB` | **`12.5 MB`** | **−17%** |
| Private working set · Processes page | `52.8 MiB` | **`48.3 MiB`** | **−5.5% to −9.6%** (3/3 lower) |
| Private working set · Performance page | `56.9 MiB` | **`49.5 MiB`** | **−2.9% to −13.2%** (3/3 lower) |
| Private working set · hidden in the tray | `56.7 MiB` | **`51.7 MiB`** | **−5.7% to −9.8%** (3/3 lower) |

<sub>Release builds, <code>scripts/perf-ab.mjs</code> with 3 alternating pairs of 8 s phases and <code>--no-capture</code>, on a 6-core PC with 8 GB of RAM and a GTX 1050 Ti. CPU use stayed within noise, below 1.3% of one core on every page. Dedicated GPU memory rose by about 4 MiB. Frame rate was not measured.</sub>

<details>
<summary><b>Every hot-path optimization in this fork</b></summary>

- **`timeline.rs`:** Zero-alloc `KeyRef`/`AsKeyRef` borrow lookup for `SeriesKey`, stack-allocated `[u8; 40]` `format_identity` in `push_usage`, removed redundant linear scans.
- **`collation.rs`:** `Keys::compare_cached` compares cached sort keys under read lock without cloning `Arc<SortKey>`.
- **`app_keys.rs` & `process_rows.rs`:** Pre-sized `by_pid`, single-alloc `prefixed_lowercase`, flattened `Row::place_under` sibling buffer, inline `Members::One(u32)` for single-process apps, static section labels.
- **`collector.rs` & `meta.rs`:** Reusable `busy_gpus` and sorted `app_pids` buffers (zero per-sample `HashSet`s), guard before cloning `unknown_adapters`, `gpu_engines.reserve`, zero-alloc `AppKey` lookup, slice `eq_ignore_ascii_case` in `is_remote_path`.
- **`lists.rs`, `history/table.rs`, `tables/body.rs` & `cell_text.rs`:** Precomputed `Owner::name_lower`, hoisted numeric search parsing, zero-alloc `OptPort` `Display`, in-place `HistoryTable` cache comparison, packed `TableBody::Frame::columns`, guarded `needs_mask` in `prepaint`, deduplicated per-cell mask in `paint`.

</details>

---

## 🖥 Interface

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screenshot-en-dark.png">
  <img src="docs/images/screenshot-en-light.png" alt="Argus Processes view with live CPU, memory, disk, network, and GPU graphs." width="100%">
</picture>

| Capability | Argus | Windows Task Manager |
| --- | --- | --- |
| Live charts | Refresh-rate-locked GPU rendering | 1 Hz stepped |
| History | **30 days** default, inspect any past spike | 60 seconds only |
| Hardware sensors | CPU temp (optional kernel sensor), power, SMART disk health | No temp or disk health |
| Network & file locks | Ports, connections, close IPv4 TCP, drag-and-drop lock lookup | Requires Resource Monitor |
| Services & startup | Start/stop/restart/delete, startup type, broken entry flags | Basic controls only |
| Leak detection | Flags suspected handle / orphan process leaks | None |

---

## 🧹 Stripped Clean

Everything annoying, promotional, or dead was removed from this fork:

- **No GitHub star nag popup** — deleted `star.rs`, settings toggle, toast ticker, sparkles overlay, and test/probe hooks.
- **No portable download nag toast** — stripped the nagging notice from `portable.rs` (kept only `Desktop::portable()` detection).
- **No community promo clutter** — removed `about/community.rs` (QQ/Discord/Telegram block) and dead `OpenCommunity`/`OpenChannel` commands.
- **No sponsor banners or growth widgets** — removed ZhenAPI sponsor ads, Trendshift/Upstar badges, star-history charts, and OSS Insight cards from `README.md` and `readme/README.en.md`.
- **No AI access** — removed the local MCP server, the command-line helper, its permissions, and its settings page.
- **No in-app updates** — removed update checks, downloads, notifications, and the What's New dialogs. New versions come from the releases page.
- **No hardware reports or first-run guide** — removed the report dialog and its sampling, and the ten-step guide. Hints about unsupported hardware stay.
- **Dead code cleaned up** — removed `frontend/gpu_usage.rs`, unused `COLUMN_FILTER`/`WidthSource` re-exports, `admin::follow_layout_once`, and gated test-only `BoundedWorker::spawn_with_limits` behind `#[cfg(test)]`.

---

## 🔧 Build

**Requirements:** Windows 10 22H2+ / Windows 11 (x64 or ARM64) · DirectX 11 · Rust 1.100+ · Node.js 24.24+ / 26.15+ · pnpm 12.29+ · VS Build Tools (C++)

```powershell
.\start.bat                                    # Dev mode
.\start.bat build                              # Release build -> target\release\argus.exe
node scripts/build.mjs --quick --skip-helpers  # Fast iteration build
```

## ✅ Verification

| Suite | Result |
| --- | --- |
| Rust workspace (`cargo test --workspace`) | `2513 passed` |

---

## License & Upstream

Maintained fork: **[vincenzoallocca/Argus](https://github.com/vincenzoallocca/Argus)** · **[Releases](https://github.com/vincenzoallocca/Argus/releases)** · **[vincenzoallocca.dev](https://vincenzoallocca.dev)**

Forked from **[Ray-lea/Argus](https://github.com/Ray-lea/Argus)**. Licensed under **[`AGPL-3.0-or-later`](LICENSE)**.

Third-party notices: [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) · Full docs: [`docs-en/`](docs-en/) · [`docs/`](docs/)

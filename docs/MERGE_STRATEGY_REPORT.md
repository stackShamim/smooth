# Optimal Strategy for Integrating Community Fork Features into `stackShamim/smooth`

**Generated:** 2026-12-30  
**Data source:** Empirical analysis of all **233 feature-bearing forks** in [forks_report_2026-12-30_0534.md](file:///d:/Github-Contributions/smooth/docs/forks_report_2026-12-30_0534.md) (against upstream `fursonek/smooth` `0.7.1`, `0b93af7`).

---

## 1. Executive Summary

Do **not** try to merge or cherry-pick dozens of forks directly into `main`. Our scan of all 233 feature-bearing forks proves why naive merging collapses immediately:

1. **Extreme conflict concentration:** **87%** of feature forks edit `crates/shell/src/app.rs`, **85%** edit `crates/core/src/config.rs`, and **84%** edit `crates/shell/src/views/settings.rs`.
2. **Version drift:** **179 of 233 feature forks (77%)** are still based on **pre-`0.7.0`** (`behind_by > 300`), while only **30 forks (13%)** are synced to `0.7.1` (`behind_by == 0`).
3. **Massive duplication:** Dozens of forks implement the *same* feature differently (Liquid Glass, Antigravity quotas, Google Calendar, tray fixes, Win10 support, localization).

**The optimal approach is a 4-part "Curated Extraction" pipeline:**
1. **Rebase onto upstream `0.7.1` first** — your local checkout is at `0.5.0` (`54532c4`, **653 commits behind `origin/main`**), so rebasing alone gives you **773 PRs worth of features for free**.
2. **Pick one best-in-class winner per feature slot** (never merge competing implementations).
3. **Isolate every added feature** behind **separate modules/crates + Cargo feature flags + `#[serde(default)]` config sub-structs** so Smooth stays lean, zero-cost when off, and easy to rebase onto upstream `0.8+`.
4. **Port in strict ROI waves:** isolated crates & `behind == 0` surgical commits first, curated `0.7.x` features second, and heavy pre-`0.7` features re-implemented by behavior spec (or replaced by **Rhai scripted widgets**!) last.

---

## 2. Empirical Evidence from All 233 Feature Forks

### 2.1 Conflict Heatmap (Why Raw `git merge` Fails)

| Forks Touching File | % of Feature Forks | File |
|---:|---:|---|
| 204 | **87%** | `crates/shell/src/app.rs` |
| 200 | **85%** | `crates/core/src/config.rs` |
| 196 | **84%** | `crates/shell/src/views/settings.rs` |
| 185 | **79%** | `crates/shell/src/state.rs` |
| 177 | **75%** | `crates/shell/src/views/bar.rs` |
| 163 | **69%** | `crates/shell/src/input.rs` |
| 161 | **69%** | `crates/shell/src/acts.rs` |
| 161 | **69%** | `crates/shell/src/render.rs` |
| 159 | **68%** | `README.md` |
| 156 | **66%** | `crates/shell/src/jobs.rs` |
| 154 | **66%** | `crates/shell/src/views/mod.rs` |
| 153 | **65%** | `crates/shell/src/overlay.rs` |
| 136 | **58%** | `crates/shell/src/ui.rs` |
| 135 | **57%** | `crates/shell/src/views/widgets.rs` |
| 127–132 | **54–56%** | `crates/core/src/lang/*.txt` & `Cargo.toml` |

**Takeaway:** Every fork touches the same ~10 hub files. Merging more than 2–3 forks verbatim guarantees cascading conflicts and broken `config.rs` / `lang/*.txt` schemas.

### 2.2 Fork Freshness Distribution

| Distance Behind `origin/main` (`0.7.1`) | Count | Share | Integration Strategy |
|---|---:|---:|---|
| `0` commits behind (synced to `0.7.1`) | **30** | 13% | Direct cherry-pick / clean diff port |
| `1–20` commits behind (`0.7.0`) | **9** | 4% | Very low-friction diff port |
| `21–300` commits behind (`0.6.x`) | **15** | 6% | Selective file-level port |
| `> 300` commits behind (pre-`0.7.0`) | **179** | **77%** | **Never merge git history** — extract behavior/code snippet only |

### 2.3 Isolated New Crates Found Across Forks (Easiest Architecture to Adopt)

These forks already proved which features decompose cleanly into standalone workspace crates:

| New Crate | Source Fork | Purpose |
|---|---|---|
| `crates/ctl` | `qarlus/smooth` | `smoothctl` CLI for scripting & AI agents |
| `crates/nitro` | `LocketX/smooth-acer-nitrosense` | Acer NitroSense fan/thermal profile switcher |
| `crates/stt` | `andrejsstepanovs/smooth` | Native speech-to-text (clipboard workflow) |
| `crates/files` / `crates/desk` / `crates/kit` | `richthej/smooth` | Optional file explorer, desktop wallpapers & widgets |
| `crates/pack` | `by-sonic/smooth-ru` | Packaging/installer tooling |
| `crates/linux` / `crates/scene` | `SannyGrooves/smooth-Linux-`, `calebtrueman/Linden` | Linux ports (out of scope for a Windows-first fork) |

---

## 3. Target Architecture: How to Add Every Feature Without Breaking Smooth

Smooth's biggest strengths are its **tiny single binary (~4 MB)**, **near-zero idle CPU**, and **fast upstream iteration**. To add dozens of unique features without creating an unmaintainable monolith:

### 3.1 Minimal-Seam Pattern (Keep Hub Diffs Tiny)
For every ported feature, put **95% of its code in its own file/crate** and touch each hub file with **1–3 lines max**:
- `crates/core/src/config.rs`: one optional sub-struct field with `#[serde(default)]` (so old configs never break).
- `crates/shell/src/acts.rs`: one enum variant delegating to `features::<name>::handle(...)`.
- `crates/shell/src/views/settings.rs`: one toggle/section entry delegating to `views::<name>_settings(...)`.
- `crates/shell/src/views/bar.rs`: one island registration delegating to `islands::<name>::draw(...)`.
- **Every new feature defaults to `off`** (matching upstream `0.7.0`'s philosophy) and has zero background polling while disabled.

### 3.2 Cargo Feature Flags for Heavy Dependencies
Compile-time opt-in flags protect binary size, compile speed, and security surface:
- `feat-liquid-glass` (D3D11 shader lens / refraction)
- `feat-rhai-widgets` (scripted custom islands — **see §4 Force Multiplier**)
- `feat-screen-record` (MP4 capture & encoding)
- `feat-stt` (speech-to-text microphone pipeline)
- `feat-google-sync` / `feat-gmail` (OAuth flows)
- `feat-ai-chat` (built-in Claude/Gemini chat UI)
- `feat-ctl` (`smoothctl` CLI companion binary)

### 3.3 Language Strings Strategy
54–56% of forks conflict on `crates/core/src/lang/*.txt`. Add new feature strings to **English first** (with automatic fallback for the other 39 languages) instead of modifying 40 translation files per feature PR.

---

## 4. Force Multiplier: Don't Port 30 One-Off Islands — Port `Rhai` Widgets Once

A huge fraction of the 233 forks just add **one custom status island** (currency/gold rates, Docker count, qBittorrent speed, GitHub branch activity, custom JSON widget, MeteoAlarm, etc.).

Instead of maintaining 30 separate Rust islands forever, **porting `doanlong266/smooth`'s opt-in Rhai scripted widget engine** (plus `AledSouza/smooth`'s custom JSON widget spec) lets users — and you — add any new data-driven island as a **tiny script file with zero Rust rebuilds and zero upstream merge conflicts!**

---

## 5. Recommended Integration Waves (1 Best Winner per Slot)

### Wave 0 — Foundation (Do Before Porting Anything)
1. **Rebase `stackShamim/smooth` onto `origin/main` (`0.7.1`).** You immediately inherit upstream `0.7.0` + `0.7.1` (vertical bar, Start folders, GPU island, Bluetooth battery rings, lyrics, OCR, QR codes, encrypted clipboard, Win+X menu, Hibernate, Night Light, Airplane/Hotspot/VPN/Battery Saver/mic-mute, window peek, Alt+Tab close, Electron notifications, 40 languages + RTL).
2. Re-apply your existing 2 commits (`Scoop` manifest + case-insensitive notification sender matching).
3. Create a `docs/FEATURE_LEDGER.md` tracking each feature slot: `Slot | Winner Fork | Commit SHA | Cargo Flag | Status | Upstream PR?`.

### Wave 1 — Surgical, Fresh (`behind <= 3`), Lowest-Conflict Wins
Clean single-purpose features already rebased onto `0.7.0` / `0.7.1`:

| Feature | Recommended Source | Behind | Scope |
|---|---|---:|---|
| OpenCode AI limits | [ridvanaslan0/smooth](https://github.com/ridvanaslan0/smooth) | 0 | 1 commit |
| Everything advanced search & sorting | [rhurta/smooth](https://github.com/rhurta/smooth) | 0 | 1 commit, 9 files |
| Multi-window marks + marquee pill | [simai1/smooth](https://github.com/simai1/smooth) | 0 | 3 commits, 9 files |
| Antigravity CLI auto-polling & provider logos | [Notme08/smooth](https://github.com/Notme08/smooth) | 3 | 1 commit, 11 files |
| Desktop toggle + overflow drag + multi-monitor cleanup | [TuYun0906/smooth](https://github.com/TuYun0906/smooth) | 3 | 1 commit, 6 files |
| `smoothctl` CLI for scripts & AI agents | [qarlus/smooth](https://github.com/qarlus/smooth) | — | Isolated `crates/ctl` |
| Acer NitroSense profile switcher | [LocketX/smooth-acer-nitrosense](https://github.com/LocketX/smooth-acer-nitrosense) | 0 | Isolated `crates/nitro` |

### Wave 2 — High-Impact Core Features (One Winner per Slot from `behind == 0` / Active Forks)

| Feature Slot | Pick This Winner | Avoid Duplicating With | Why |
|---|---|---|---|
| **Liquid Glass / Refraction** | `Aluokaking/smooth` (`behind=0`) *or* `Walifun/Smooth-U` (`behind=5`, 109★) | 15+ other glass forks | Most polished D3D11 implementations; pick **one** shader pipeline. |
| **Notification Island w/ Countdown Ring** | `Pancer101/smooth` (`behind=0`) | `ahmedebaya`, `alessandroferraridev` | Already on `0.7.1`, clean stacking + preview render. |
| **Per-Core CPU + Stacked Memory Bar** | `Agomy/smooth-extended` (`behind=0`) | `callmedinh-bmt`, `links-dev` | Already on `0.7.1`, clickable process rows. |
| **Logitech & Controller Batteries** | `AkiVonAkira/smooth` (`behind=0`) | `pep287`, `hhormax`, `Falmz/Opal` | Clean native reader without requiring external BatteryHub. |
| **Recent Items (Zed/VS Code/RDP) + BT Pair** | `wy122804912/smooth` (`behind=0`) | `aovkk02-spec`, `spankersq` | Already on `0.7.1` with Jump List fallback. |
| **Phone Link HUD + 2-col Upright Tray** | `sabinoprograma/smooth` (`behind=0`) | — | Already on `0.7.1`, crisp vertical-bar polish. |
| **Obsidian Quick Notes + 2-way GCal** | `ahmedebaya/smooth` (`behind=0`) | `Dago0025`, `MMETehrani` | Already on `0.7.1` (borrow GTasks from `Dago0025` if desired). |
| **Minimize-to-Icon & Unread Badge Circles** | `by-sonic/smooth-ru` (`behind=0`, 34★) | `Zaboon`, `iamhalis`, `ThanhThien-coder` | Most active & synced to `0.7.1`. |
| **Alarms, Reminders & Shutdown Timer** | `basarersek/smooth` (`behind=0`, 7★) | — | Synced to `0.7.1`, plus cover-derived dynamic colors. |
| **Spotlight Centered Launcher** | `Aluokaking/smooth` (`behind=0`) | `IcekingJason/Velour` | Cleaner single-pass diff on `0.7.1`. |

### Wave 3 — Heavy / Pre-`0.7` Features (Port by Spec, Behind Cargo Flags)
Re-implement cleanly onto `0.7.1` rather than merging git history:
- **Rhai Scripted Widgets** (`doanlong266/smooth`) — unlocks custom info islands without forks.
- **Native Speech-to-Text** (`andrejsstepanovs/smooth`, `crates/stt`).
- **Built-in MP4 Screen Recorder & Vector Capture Editor** (`Vishy-MK/smooth`, `tomtothetiddy-hub/Drift`).
- **Taskbar Audio Visualizer** (`jomski77/smooth`).
- **macOS Dock Cosine-Bell Fisheye Magnification** (`MMETehrani/smooth-pro`).
- **Gmail OAuth Inbox & Local TOTP** (`Lonivxy/smooth`).
- **Classic Outlook Local Calendar** (`stevenxoyo/smooth`).
- **Galaxy Buds3 Pro Controls** (`trongandev/smooth`).
- **Security Hardening** (signed update manifest / Authenticode from `putman-technologies/PutmanSmooth`, state encryption audit from `Azaki12/smooth`).

### Wave 4 — Explicitly Skip (Low ROI or Wrong Scope)
- **Cross-platform ports** (`Linden`, `Elasfari`, `SannyGrooves`, `IrfanNG`) — separate OS architectures.
- **Localization-only forks** — upstream `0.7.0` already has 40 languages + RTL.
- **Rebrands / full-OS suites** (`stillbar`, `WinTaskX`, `ButterSmooth`, `Clearpane`'s entire Explorer replacement) — consider launching external companions instead of bloating the bar binary.
- **Windows 10 forks** — only pull specific Win10 compat shims if you actively target Win10 users.

---

## 6. Efficient Day-to-Day Workflow (How to Execute Fast)

1. **One feature = one git branch** off your `0.7.1`-based `main`:
   ```powershell
   git checkout -b feat/opencode-limits main
   ```
2. **Inspect the fork's exact diff without cloning 200 repos** — use GitHub compare patch URLs:
   ```powershell
   gh api repos/fursonek/smooth/compare/main...ridvanaslan0:main -H "Accept: application/vnd.github.diff"
   ```
3. **Mandatory gate before merging each feature branch into your `main`:**
   - `cargo test --workspace`
   - `cargo clippy --all-targets`
   - `smooth --try` visual smoke test (does **not** touch Explorer taskbar!)
   - Check binary size & idle CPU delta (verify disabled features cost ~0 ms).
4. **Stay synced with upstream smoothly:**
   - Run `python scripts/analyze_forks.py --download-images` weekly/monthly (incremental cache keeps API usage tiny!).
   - Rebase your `main` onto `origin/main` regularly — because every feature lives behind clean module seams, conflicts stay localized to 1–3 lines in hub files.
5. **Contribute back where sensible:**
   - Small, clean features (like OpenCode limits, Everything sorting, NitroSense, Logitech batteries) are easy PRs to `fursonek/smooth` — **every feature upstream accepts is one less feature you have to maintain forever.**

---

## 7. Quick Decision Checklist Before Adding Any Fork Feature

Before porting any feature, answer these 4 questions:
- [ ] **Is it already in upstream `0.7.1`?** (Check `CHANGELOG.md` first — `0.7.0` absorbed 773 PRs.)
- [ ] **Could it be a Rhai script / external companion instead of core Rust code?**
- [ ] **Can it be isolated in one file/crate + a default-off toggle?**
- [ ] **Does it respect Smooth's privacy & idle-CPU ethos?** (Opt-in network calls, zero polling while hidden/off, no telemetry.)

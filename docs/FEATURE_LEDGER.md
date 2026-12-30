# Feature Ledger — `Stacked` (`stackShamim/smooth`)

Living single source of truth tracking every evaluated feature slot, chosen winner fork, competing/duplicate forks (do not re-evaluate unless they ship something genuinely new), Cargo flag, and status.

**Last updated:** 2026-12-30 (baseline scan: `fursonek/smooth` `0.7.1` @ `0b93af7`)

**Status values:** `Planned` · `In Progress` · `Ported` · `Upstreamed` · `Deferred` · `Rejected`

---

## Wave 0 — Foundation & Rebrand

| Slot | Task / Source | SHA / Ref | Cargo Flag | Status | Notes |
|---|---|---|---|---|---|
| `base-0.7.1` | Rebase onto `fursonek/smooth:main` (`0.7.1`) | `0b93af7` | core | Done | Branch `wave0/stacked-0.7.1` created cleanly from `origin/main` |
| `reapply-fork` | Re-apply `stackShamim/smooth` Scoop manifest & case-insensitive notification matching | `7a9347d`, `57118ca` | core | Done | Both commits cherry-picked cleanly onto `0.7.1` |
| `rebrand` | Apply `Stacked` side-by-side identity (`stacked.exe` / `STACKED_HOME`) per [REBRAND_GUIDE.md](REBRAND_GUIDE.md) | `wave0/stacked-0.7.1` | core | Done | All 12 identity points rebranded; `Shell_TrayWnd` preserved; workspace tests pass |
| `feat-seams` | Create `crates/shell/src/features/` + Cargo feature flags skeleton | — | core | Planned | Keeps hub-file edits to 1–3 lines |

---

## Wave 1 — Surgical & Isolated (`behind <= 3` or dedicated crate)

| Slot | Feature | Winner Fork | Ref / SHA | Competing / Duplicate Forks | Cargo Flag | Status |
|---|---|---|---|---|---|---|
| `ai-opencode` | OpenCode AI plan limits | `ridvanaslan0/smooth` | `049f601` (`d274a9a`) | `atostivint/smooth` | core | Ported |
| `search-everything` | Everything advanced search & sorting | `rhurta/smooth` | 1 commit (`910da49`) | `damian5602`, `IcekingJason/Velour` | core | Ported |
| `bar-window-marks` | Multi-window marks + static marquee pill | `simai1/smooth` | `bar.rs` hunks (`6cc1207`) | — | core | Ported |
| `ai-antigravity` | Antigravity CLI auto-poll & provider logos | `Notme08/smooth` | 1 commit (`79cc60e`) | `GaBoron`, `ahmthn`, `callmedinh-bmt`, `AledSouza`, `ihyeonjun`, `Mavenara`, `MaTaReaL`, `sev7eny` | core | Ported |
| `bar-desktop-drag` | Desktop toggle + overflow drag + multi-mon cleanup | `TuYun0906/smooth` | 1 commit (`5f20756`) | — | core | Ported |
| `cli-smoothctl` | `stackedctl` CLI for scripts & AI agents | `qarlus/smooth` | `55496fd` (`crates/ctl`) | — | core (`stacked-ctl`) | Ported |
| `hw-nitrosense` | Acer NitroSense profile switcher | `LocketX/smooth-acer-nitrosense` | `crates/nitro` (behind 0) | — | `feat-nitro` | Rejected (skipped) |

---

## Wave 2 — Core Editions (1 Winner per Slot, Active `0.7.x` Forks)

| Slot | Feature | Winner Fork | Competing / Duplicate Forks | Cargo Flag | Status |
|---|---|---|---|---|---|
| `visual-liquid-glass` | D3D11 Liquid Glass / refraction (pick **1**) | `Aluokaking/smooth` (behind 0) *or* `Walifun/Smooth-U` (behind 5, 109★) | `RuslanAdyghe`, `123gg456atonix`, `basarersek`, `pmwork-personal`, `haxllo`, `verf1x`, `jing378`, `vietanh1109ab` | `feat-liquid-glass` | Planned |
| `notif-top-island` | Unified notifications: `Island` (`TopCenter`) + stacked corners + optional `CountdownRing` + `Animation` (`Spring`/`Drop`/`Slide`/`Pop`) + live preview on tap | `Pancer101/smooth` (`2b18eae`, unified w/ `0.7.1` `alerts`) + Stacked native | `ahmedebaya`, `alessandroferraridev` | core | Ported — **Settings → Notifications → `Show new ones` (`Off`/`Pill`/`Island`/`↖`/`↗`/`↙`/`↘`)**, `Countdown ring`, `Animation` (`Spring`/`Drop`/`Slide`/`Pop`), `Test notification` |
| `telemetry-cpu-mem` | Colored stacked memory bar + per-core dual-thread CPU graph | `Agomy/smooth-extended` (`fe4b50a`, `0c84a37`) | `callmedinh-bmt`, `links-dev`, `mohmmed50`, `sTim1312` | core | Ported — **Bar → `Memory` & `Processor` islands** *(0 new settings)* |
| `telemetry-dashboard` | Full-screen hardware dashboard + portrait `Summary`/`Details` meter panel toggle (`bar.meter_panel`) | `Agomy/smooth-extended` (`e872780`, `8d88fb9`) + Stacked native | — | core | Ported — **Any meter panel → Details/Summary icon or Expand icon**, **Settings → Islands → `Meter panel`**, **Search → `Dashboard`**, **Settings → General → `Open the dashboard again`** |
| `hw-logitech-batt` | Logitech wireless & controller batteries | `AkiVonAkira/smooth` (`27aadf8`) | `pep287`, `hhormax`, `Falmz/Opal` | core | Ported — **Settings → Islands → `Batteries of devices`** *(reveals `Show percentages` when on)* |
| `apps-recent-bt` | Zed / VS Code / RDP recent projects in native jump list *(BT connect/disconnect already in `0.7.1` `net.rs`)* | `wy122804912/smooth` (`ae2caf0`, recent readers only) | `aovkk02-spec`, `spankersq`, `t-aayu` | core | Ported — **Right-click `Zed` / `VS Code` / `Remote Desktop` on bar** *(reuses `jumps.rs` & `sqlite.rs`)* |
| `vertical-phonelink` | Phone Link HUD + 2-col upright tray + 80 ms hover | `sabinoprograma/smooth` (`d6c95e7`) | — | core | Ported — **Settings → Start and search → `Phone Link panel`** *(+ `Show all tray icons` on Islands)* |
| `prod-obsidian-gcal` | Obsidian Quick Notes *(Google Calendar 2-way sync dropped)* | `ahmedebaya/smooth` (`cd7840a`, Quick Notes) | `Dago0025`, `MMETehrani` | core | Ported (Notes only; GCal dropped) — **Settings → `Notes`** *(own sidebar page!)* |
| `mac-minimize-badge` | Minimize-to-icon animation + red unread badge counts | `by-sonic/smooth-ru` (`90d483a`, 34★) | `Zaboon`, `iamhalis`, `ThanhThien-coder`, `igonigonzalez` | core | Upstreamed (already in `0.7.1`: dedicated `HSHELL_GETMINRECT` thread in `win.rs` + `Badge::Number` in `ui.rs`) |
| `time-alarms-shutdown` | Alarms + Shut down / Restart / Sleep timer islands & panels | `basarersek/smooth` (`532e147`, alarms & shutdown) | — | core | Ported — **Settings → Islands → `Alarms` / `Shut down timer`** *(default off)* |
| `search-spotlight` | Centered Spotlight launcher (40% work area) | `Aluokaking/smooth` (behind 0) | `IcekingJason/Velour` | core | Planned |

---

## Wave 3 — Force Multiplier & Heavy Opt-In Features (Port by Spec)

| Slot | Feature | Primary Spec Source | Cargo Flag | Status | Notes |
|---|---|---|---|---|---|
| `ext-rhai-widgets` | **Rhai scripted custom widgets** | `doanlong266/smooth` (+ `AledSouza` JSON spec) | `feat-rhai-widgets` | Planned | Replaces ~30 one-off custom info islands |
| `audio-stt` | Native speech-to-text (clipboard workflow) | `andrejsstepanovs/smooth` (`crates/stt`) | `feat-stt` | Planned | Opt-in mic capture |
| `capture-recorder` | MP4 screen recorder + vector annotation editor | `Vishy-MK/smooth`, `tomtothetiddy-hub/Drift` | `feat-screen-record` | Planned | Heavy media deps |
| `audio-visualizer` | Configurable taskbar audio visualizer | `jomski77/smooth` | core (off by default) | Planned | Zero cost when off |
| `dock-fisheye` | macOS cosine-bell fisheye magnification | `MMETehrani/smooth-pro` | core (off by default) | Planned | Pre-`0.7` fork; port math only |
| `prod-gmail-totp` | Gmail OAuth inbox + local TOTP widget | `Lonivxy/smooth` | `feat-gmail` | Planned | OAuth + pooled HTTPS |
| `prod-outlook-local` | Local Classic Outlook calendar source | `stevenxoyo/smooth` | `feat-outlook` | Planned | Opt-in COM read |
| `hw-galaxy-buds` | Galaxy Buds3 Pro controls & Devices island | `trongandev/smooth` | core | Planned | Check overlap w/ `hw-logitech-batt` |
| `sec-hardening` | Signed update manifest + Authenticode + state encryption | `putman-technologies/PutmanSmooth`, `Azaki12/smooth` | core | Planned | High-value trust improvements |
| `ai-chat-agent` | In-panel Claude / Gemini chat | `davekg8/smooth`, `icadux/smooth` | `feat-ai-chat` | Deferred | Keep optional due to scope/API keys |

---

## Explicitly Rejected / Out-of-Scope Categories

| Category | Examples | Reason |
|---|---|---|
| Cross-platform ports | `calebtrueman/Linden`, `Elasfari/smooth`, `SannyGrooves/smooth-Linux-`, `IrfanNG/smooth` | Different OS architectures (Windows-first fork) |
| Localization-only forks | `whgds1360`, `0401lucky`, `XianYuYaaa`, etc. | Upstream `0.7.0` ships 40 languages + RTL natively |
| Rebrands / full-OS suites | `stillbar`, `WinTaskX`, `ButterSmooth`, `Clearpane` Explorer | Out of scope for a lean bar/launcher binary |
| One-off static info islands | Currency, Docker, qBittorrent, etc. | Implement as **Rhai widget scripts** once `ext-rhai-widgets` lands |
| Pre-`0.7` duplicate fixes | Tray/Alt+Tab/Win+D patches from `0.4–0.6` forks | Most already merged in upstream `0.7.0` / `0.7.1` |

---

## Verified Screenshots (Live `/wingmode` Evidence)

All live bar/panel shots captured on the **main (primary) 1920×1080 screen** via `wingmode.exe shot --monitor 0`; Settings shots captured via `wingmode:look`.

### `cli-smoothctl` — Live `stackedctl` Focus Pill & Primary Bar
![Stacked primary bar with live 15:00 Focus pill](assets/verified/cli-smoothctl/bar-focus-pill.png)

### `ai-antigravity` & `ai-opencode` — Live AI Limits Panel & Settings
![AI limits panel showing Antigravity and OpenCode](assets/verified/ai-antigravity/panel.png)
![AI limits settings page](assets/verified/ai-antigravity/settings.jpg)

### `prod-obsidian-gcal` — Obsidian Quick Notes Tab, Home Panel & Settings
![Home panel showing Notes 1 tab](assets/verified/prod-obsidian-gcal/home-panel.png)
![Obsidian Quick Notes tab live](assets/verified/prod-obsidian-gcal/notes-tab.png)
![Notes settings page](assets/verified/prod-obsidian-gcal/settings.jpg)

### `vertical-phonelink` — Start Menu & Phone Link Panel Toggle
![Start menu on primary screen](assets/verified/vertical-phonelink/start-menu.png)
![Start and search settings showing Phone Link panel](assets/verified/vertical-phonelink/settings.jpg)

### `search-everything` — Everything Sort File Results
![Start and search settings showing Sort file results](assets/verified/search-everything/settings.jpg)

### `telemetry-cpu-mem` — Colored Stacked Memory Bar & Per-Core CPU Graph
![Stacked memory bar inside Memory panel](assets/verified/telemetry-cpu-mem/memory-panel.png)
![Processor panel showing live 4x2 per-core dual-thread sparkline grid](assets/verified/telemetry-cpu-mem/cpu-panel.png)
![Primary bar showing Memory island](assets/verified/telemetry-cpu-mem/bar.png)

### `notif-top-island` — Unified Top Island & Stacked Corner Notifications
![Single animated top notification island with glowing countdown ring](assets/verified/notif-top-island/island-single.png)
![Two stacked top notification islands with independent draining rings](assets/verified/notif-top-island/island-stack.png)
![Three stacked bottom-right corner cards with glowing countdown rings](assets/verified/notif-top-island/corner-stack.png)
![Live corner card with unified Spring animation and countdown ring](assets/verified/notif-top-island/anim-spring-live.png)
![Two stacked top-left notifications using the exact same unified pill component](assets/verified/notif-top-island/unified-corner-stack.png)

### `hw-logitech-batt` — Batteries of Devices
![Islands settings showing Batteries of devices](assets/verified/hw-logitech-batt/settings.jpg)

### `time-alarms-shutdown` — Alarms & Shut Down Timer Panels
![Alarms panel live on primary screen](assets/verified/time-alarms-shutdown/alarms-panel.png)
![Shut down timer panel live on primary screen](assets/verified/time-alarms-shutdown/shutdown-panel.png)

### `telemetry-dashboard` — Full-Screen Hardware Dashboard & Portrait Meter Panels
![Processor panel showing new Open the dashboard button](assets/verified/telemetry-dashboard/processor-panel.png)
![Live full-screen hardware dashboard on primary screen](assets/verified/telemetry-dashboard/dashboard-live.png)
![Processor summary panel with Details / Dashboard / Task Manager buttons](assets/verified/telemetry-dashboard/cpu-summary.png)
![Processor portrait Details panel with per-core curves and clock speed](assets/verified/telemetry-dashboard/cpu-details.png)
![Disks portrait Details panel with per-drive curves and per-program I/O](assets/verified/telemetry-dashboard/disk-details.png)

### `apps-recent-bt` — Zed Recent Projects in Native Jump List
![Right-clicking Zed on the bar showing Recent -> Automation](assets/verified/apps-recent-bt/zed-jump-list.png)

---

## Update Protocol (For Future Agent Runs)

When `python scripts/analyze_forks.py --download-images` detects new commits or forks:
1. Check if the feature already belongs to an existing slot above.
2. If it's a better implementation than the current `Planned` winner, swap it and move the old winner to *Competing / Duplicate Forks*.
3. If it's a genuinely new unique feature, append a new row with `slot`, `source fork`, `SHA`, `behind_by`, and recommended `Cargo flag`.
4. Never delete `Ported` or `Rejected` rows — they are the memory preventing duplicate work across agent sessions.

# Deep Forks Review: `fursonek/smooth`

**Generated:** 2026-12-30 05:19 (+06:00)  
**Upstream:** [fursonek/smooth](https://github.com/fursonek/smooth) — `main` at **`0.7.1`** (`0b93af7`, pushed `2026-12-29`), **11,993 stars**, **1,323 forks**  
**Previous report:** [FORKS_REPORT.md](file:///d:/Github-Contributions/smooth/docs/FORKS_REPORT.md) (2026-12-26, 17 forks)

---

## 1. Methodology & Scan Coverage

1. Paginated GitHub REST API (`repos/fursonek/smooth/forks`) — fetched **1,300** fork entries.
2. Filtered to forks with `pushed_at > created_at` — **777** active candidate forks.
3. Compared each candidate against `fursonek/smooth:main` (`0.7.1`) via GitHub `compare` API:
   - **295 forks** are ahead of upstream `main` (`ahead_by > 0`).
   - **479 forks** have no commits ahead (synced or stale).
   - **3 forks** are archived/disabled (`phanhuynh2606/SmoothX-fork`, `danghoangdong79/smooth`, `ABING1111/smooth`).
4. Cross-checked latest GitHub Releases across **173 priority forks** (**102** publish their own releases), inspected commit histories, touched crates/files, and READMEs of flagship forks.
5. Cross-checked features against upstream **`0.7.0` / `0.7.1` CHANGELOG** (which already absorbed **773 PRs and 563 issues** on 2026-12-29, including vertical bar, left/right bar zones, full-strip glass, 40 languages + RTL Arabic/Persian, Persian/Islamic/Hebrew/lunar secondary calendars, Start folders & A–Z list, Bluetooth battery rings, GPU island, LRCLIB lyrics, OCR, QR codes, encrypted clipboard, download pill, Win+X menu, Hibernate, Night Light, Airplane/Hotspot/VPN/Battery Saver/mic-mute tiles, window peek, Alt+Tab close button, and Electron notification activation).

### Distribution of the 295 Ahead Forks

| Bucket | Count | Notes |
|---|---:|---|
| 10+ commits ahead | 98 | Major editions, ports, long-running personal forks |
| 2–9 commits ahead | 151 | Targeted feature additions, localizations, themes |
| 1 commit ahead | 46 | Single features, CI workflows, minor tweaks |
| Forks with `stars > 0` | 23 | Highest: `Walifun/Smooth-U` (109★), `by-sonic/smooth-ru` (34★), `basarersek/smooth` (7★) |

---

## 2. Master Summary Table (Feature-Bearing Forks)

Sorted by prominence (stars, uniqueness, upstream freshness, and feature scope).

| Fork | Stars | Ahead / Behind | Latest Release | Pushed | Category | Core New Features (Beyond/Distinct from Upstream 0.7.1) |
|---|---:|---:|---|---|---|---|
| [Walifun/Smooth-U](https://github.com/Walifun/Smooth-U) | 109 | 36 / 5 | `v0.7.0` (2026-12-29) | 2026-12-29 | Flagship | D3D11 Liquid Glass (8 optical params), dynamic motion style, compact status bar while hidden, Chinese chat (QQ/WeChat/DingTalk) & music (NetEase) integration, lunar festivals, signed mirror updater, high-priority startup. |
| [by-sonic/smooth-ru](https://github.com/by-sonic/smooth-ru) | 34 | 62 / 0 | `v0.13.0` (2026-12-29) | 2026-12-29 | Flagship | Mac style (SF Pro one-click fetch + Mac cursors), red unread badge counters, minimize-to-own-icon animation, Windows-wide Mac font option, full Russian fork (`crates/pack`). |
| [basarersek/smooth](https://github.com/basarersek/smooth) | 7 | 122 / 0 | `v0.12.0` (2026-12-29) | 2026-12-29 | Flagship | Live edge-bending glass, reminders & alarms, shutdown timer, cover-derived colors, calendar travel, slide-out list rows, silent unattended updates, clear button, custom logo. |
| [123gg456atonix/smooth](https://github.com/123gg456atonix/smooth) | 4 | 59 / 542 | `v0.6.0-fork.3.3` (2026-12-28) | 2026-12-29 | Flagship / Base | Origin of Liquid Glass, Wallpaper Engine, Spotify SMTC, press styles, elevated tray handling, backdrop shadow/radius/opacity, elevated autostart, Win+D/Alt+Tab preview fixes. |
| [RuslanAdyghe/smooth-liquid-glass](https://github.com/RuslanAdyghe/smooth-liquid-glass) | 3 | 166 / 3 | `v0.7.0-light.1` (2026-12-29) | 2026-12-29 | Flagship | *Smooth Light*: lighter Liquid Glass built on `123gg456atonix` + `0.7.x`, Steam downloads on bar, top notifications, music pill variants, Quick Settings player, T3 Code chat, grouped settings. |
| [surith-1408/smooth](https://github.com/surith-1408/smooth) | 2 | 80 / 542 | `v1.2.1` (2026-12-29) | 2026-12-29 | Windowing | Wide window switcher with window-shaped previews, drag-out from switcher to split-screen, pointer icon highlight, contextual panel anchoring. |
| [Timidis1/clearpane](https://github.com/Timidis1/clearpane) | 1 | 80 / 542 | `v0.5.0` (2026-12-29) | 2026-12-29 | Desktop Suite | Full *Clearpane* shell: custom File Explorer, Task Manager, settings app, desktop context menu, deduplicated notifications. |
| [MMETehrani/smooth-pro](https://github.com/MMETehrani/smooth-pro) | 1 | 59 / 542 | `v0.6.0-pro.1` (2026-12-27) | 2026-12-27 | Flagship | True macOS Dock cosine-bell fisheye magnification, Google Calendar & Tasks OAuth, Recycle Bin on bar, clipboard categories/notes, Magnifier slider, recent bar apps, Jalali calendar. |
| [jamez243/smooth](https://github.com/jamez243/smooth) | 1 | 63 / 0 | `v0.7.2003` (2026-12-29) | 2026-12-29 | AI & Customization | Multi-provider AI models integration, standalone Settings window with color wheel, per-screen bar height/size, rearrangeable bar parts, fork auto-updater merging non-conflicting upstream releases. |
| [X1nDi/smooth](https://github.com/X1nDi/smooth) | 1 | 16 / 542 | `v0.6.0` (2026-12-27) | 2026-12-27 | Search & System | Start search commands (public IP, currency conversion, volume, brightness), Night Light coalesced tile, Russian l10n. |
| [sufiyaanEX/smooth](https://github.com/sufiyaanEX/smooth) | 1 | 4 / 136 | `v0.6.1-lockin` (2026-12-29) | 2026-12-29 | Productivity | *Lock In* study planner tab with calendar integration, floating bar task pill, unit tests in `crates/core`. |
| [ridvanaslan0/smooth](https://github.com/ridvanaslan0/smooth) | 1 | 1 / 0 | — | 2026-12-29 | AI Limits | Adds **OpenCode** to AI plan limits (rebased directly on `0.7.1`). |
| [calebtrueman/Linden](https://github.com/calebtrueman/Linden) | 0 | 43 / 542 | `v0.7.0` (2026-12-28) | 2026-12-28 | Linux Port | Full desktop shell for **Fedora 45 / KDE Plasma 6 (Wayland)** replacing `plasmashell`; ships RPM installer, lock/login screen, GPU rendering, KDE theming (~110 MB RAM). |
| [Elasfari/smooth](https://github.com/Elasfari/smooth) | 0 | 7 / 542 | `linux-0.6.0-preview.1` (2026-12-29) | 2026-12-29 | Linux Port | Pure-Rust **Linux port** targeting Wayland & X11/XWayland with CI screenshot verification. |
| [SannyGrooves/smooth-Linux-](https://github.com/SannyGrooves/smooth-Linux-) | 0 | 4 / 542 | — | 2026-12-27 | Linux Port | Linux port with **NixOS module** and session (`crates/linux`, `nix/`). |
| [IrfanNG/smooth](https://github.com/IrfanNG/smooth) | 0 | 18 / 542 | — | 2026-12-28 | macOS Port | Native **Swift/AppKit macOS MVP** (`macos/`), universal `arm64+x86_64` CI build, headless `--render-previews`. |
| [GRSdzn/smooth-win10](https://github.com/GRSdzn/smooth-win10) | 0 | 3 / 655 | — | 2026-12-28 | Win10 Port | Windows 10 port with portable profile, reversible taskbar replacement, direct volume, animated auto-hide. |
| [grogroningem-code/smooth](https://github.com/grogroningem-code/smooth) | 0 | 7 / 542 | — | 2026-12-27 | Win10 / Explorer-less | Windows 10 + **`--shell` mode** running *without Explorer* (custom desktop, selection frame, shortcuts, wallpaper, media). |
| [mechugo/smooth](https://github.com/mechugo/smooth) | 0 | 14 / 0 | — | 2026-12-29 | Win10 Port | Windows 10 port rebased on `0.7.1`, desktop corner strip, non-blocking icon queries, drag-onto-app window raise. |
| [tdw46/smooth](https://github.com/tdw46/smooth) | 0 | 184 / 542 | — | 2026-12-29 | Windowing / Files | Native window snapping/tiling with spring motion & size recovery, `rustyfiles` integration, Mission Control plan, spring Alt+Tab with guarded End Task. |
| [pabloescobar-reborn/smooth](https://github.com/pabloescobar-reborn/smooth) | 0 | 317 / 542 | `v0.11.0` (2026-12-29) | 2026-12-29 | Core / Fixes | Huge upstream-PR integration branch (317 ahead): IME inline editing, calculator comma parsing, price-vs-time quick add, admin window restore, click forwarding. |
| [nicoalenuo/smooth](https://github.com/nicoalenuo/smooth) | 0 | 223 / 542 | — | 2026-12-29 | Minimalist | Strips clipboard/web search/to-dos; adds tile reordering, music panel, show-all-tray-icons option, NVIDIA tray recovery, notification dot by clock. |
| [Pedrohcbx/smooth-mex](https://github.com/Pedrohcbx/smooth-mex) | 0 | 172 / 680 | `v0.6.0` (2026-12-26) | 2026-12-27 | Companion Suite | Includes `companion/` subproject (24 files), Explorer-less taskbar recovery, manual-only updates. |
| [nsmao-com/nice-smooth](https://github.com/nsmao-com/nice-smooth) | 0 | 109 / 136 | `v0.6.20` (2026-12-29) | 2026-12-29 | Customization | Magpie AI quotas/balances/routing, full notification reading in Home, global custom tint color, localized font family search/refresh, wheel window switching. |
| [Pancer101/smooth](https://github.com/Pancer101/smooth) | 0 | 105 / 0 | `v0.6.2` (2026-12-28) | 2026-12-29 | Notifications / UI | Animated top notification island with countdown ring & stacking, settings-island render preview, right-click close in Alt+Tab, Codex thread resolution. |
| [Agomy/smooth-extended](https://github.com/Agomy/smooth-extended) | 0 | 49 / 0 | `v0.7.1+1` (2026-12-29) | 2026-12-29 | Telemetry | Per-core CPU graph with per-thread lines, colored stacked memory bar, clickable process rows, Start icon prefetch, tray menu persistence. |
| [pmwork-personal/smooth-glass](https://github.com/pmwork-personal/smooth-glass) | 0 | 41 / 525 | `v2026.12.3` (2026-12-29) | 2026-12-29 | Glass / Search | Live edge-bending glass + black glass, draggable tray icons, **Arke** + Everything file search integration, contextual panels. |
| [davekg8/smooth](https://github.com/davekg8/smooth) | 0 | 12 / 542 | `v0.11.2` (2026-12-28) | 2026-12-28 | AI Agent | Built-in **Claude / Gemini chat** (voice, screenshots, saved conversations, model picker, **computer-use / PC actions** in 0.9.0+), left/right screen-edge islands. |
| [qarlus/smooth](https://github.com/qarlus/smooth) | 0 | 9 / 542 | `v0.6.100` (2026-12-26) | 2026-12-26 | CLI / Dev | **`smoothctl` CLI** (`crates/ctl`) for scripts & AI agents, T3 Code island, API credits remaining, remote server agents, private repo commit counter, to-dos with links. |
| [0xp47/smooth](https://github.com/0xp47/smooth) | 0 | 9 / 3 | — | 2026-12-29 | Desktop Suite | *Smooth Files* explorer, desktop widgets & menus, Gemini AI integration, glass System/Display UI, hardened fork updates. |
| [ahmedebaya/smooth](https://github.com/ahmedebaya/smooth) | 0 | 6 / 0 | `v0.7.102` (2026-12-29) | 2026-12-29 | Productivity / AI | **Obsidian-connected Quick Notes**, top-pill Dynamic Island notifications, two-way **Google Calendar sync**, opt-in **Antigravity CLI** polling (5-min & manual refresh). |
| [Lonivxy/smooth](https://github.com/Lonivxy/smooth) | 0 | 13 / 542 | — | 2026-12-28 | Productivity / Email | **Gmail OAuth inbox** (categories, mark-all-read, verification-code copy, pooled HTTPS batched metadata, new-mail alerts) + local **TOTP widget** + Liquid Glass motion. |
| [Vishy-MK/smooth](https://github.com/Vishy-MK/smooth) | 0 | 7 / 542 | — | 2026-12-28 | Capture / Record | Built-in **screen recorder to MP4** (pause, mic toggle, accent recording frame, top timer) + screenshot annotation editor. |
| [TRoetz/smooth](https://github.com/TRoetz/smooth) | 0 | 7 / 542 | `v0.7.0` (2026-12-28) | 2026-12-28 | AI / Docs | Built-in **chat, Markdown renderer, Mermaid diagrams, and editor**. |
| [daxter-morgan/smooth-fork](https://github.com/daxter-morgan/smooth-fork) | 0 | 9 / 680 | `V1.7` (2026-12-29) | 2026-12-29 | Islands / Dev | 12+ new islands (Docker containers, journal, randomizer, tarot card), transcription, privacy-redacted crash reports, service settings page. |
| [Delido/smooth](https://github.com/Delido/smooth) | 0 | 12 / 542 | `v0.11.0` (2026-12-29) | 2026-12-29 | Dev / Utilities | **`winget` app updater island**, recent VS Code folders, **LAN file sharing** between computers, Aurora effect. |
| [Quadrazld/smooth](https://github.com/Quadrazld/smooth) | 0 | 52 / 542 | `v1.4.5` (2026-12-29) | 2026-12-29 | Finance / Media | Live **currency & gold rates island** (USD/EUR/quarter gold), two-line synced lyrics for Spotify & browsers, per-screen island layouts. |
| [icadux/smooth](https://github.com/icadux/smooth) | 0 | 32 / 542 | `v0.9.0` (2026-12-28) | 2026-12-28 | AI / Utilities | **Chat with Claude** inside Home panel, side-by-side session/week Claude Code limits, cache cleaner, Game Mode tile, per-app volume player card. |
| [Falmz/Opal](https://github.com/Falmz/Opal) | 0 | 28 / 653 | `v0.7.20` (2026-12-29) | 2026-12-29 | Theming / Devices | Embedded **BatteryHub** wireless monitoring, **Wallpaper Engine themes**, RGBA palette editor, taskbar icon styling matched to WE projects. |
| [IcekingJason/Velour](https://github.com/IcekingJason/Velour) | 0 | 12 / 542 | `v0.6.1-alpha.1` (2026-12-29) | 2026-12-29 | Search | Dedicated **standalone Search panel & bar search box**, quick-launch alias tiles, Everything search, unit conversion, `PERFORMANCE.md` budgets. |
| [richthej/smooth](https://github.com/richthej/smooth) | 0 | 12 / 542 | — | 2026-12-29 | Desktop Suite | Custom crates (`crates/files`, `crates/desk`, `crates/kit`): **file explorer, desktop wallpapers & widgets**, screen swap, fullscreen window move. |
| [LocketX/smooth-acer-nitrosense](https://github.com/LocketX/smooth-acer-nitrosense) | 0 | 3 / 0 | — | 2026-12-29 | Hardware | **`crates/nitro`**: Acer NitroSense thermal/fan profile switcher in Home panel + bar button. |
| [AkiVonAkira/smooth](https://github.com/AkiVonAkira/smooth) | 0 | 8 / 0 | — | 2026-12-29 | Hardware | Native **Logitech wireless mouse/peripheral & game controller battery** reading & bar percentage indicators (on `0.7.1`). |
| [trongandev/smooth](https://github.com/trongandev/smooth) | 0 | 6 / 286 | — | 2026-12-29 | Hardware | **Galaxy Buds3 Pro** controls & dedicated Devices island. |
| [Santatech3804/smooth](https://github.com/Santatech3804/smooth) | 0 | 13 / 542 | — | 2026-12-28 | Audio | **Browser extension** showing every playing browser tab, auto-offer switching audio to newly connected headphones, dual-output audio preview. |
| [damian5602/smooth](https://github.com/damian5602/smooth) | 0 | 19 / 542 | `v0.7.33` (2026-12-29) | 2026-12-29 | Gaming / Search | **Steam download rate & ETA tracking** with client icons, Everything file search, reader setup, fork updater. |
| [troufiniou/smooth](https://github.com/troufiniou/smooth) | 0 | 18 / 5 | — | 2026-12-29 | Integrations | **qBittorrent** island (via `qui`), **MeteoAlarm** short weather warnings feed, extended weather history/air quality. |
| [naserme/smooth-custom](https://github.com/naserme/smooth-custom) | 0 | 19 / 653 | `v0.5.0-custom.9` (2026-12-29) | 2026-12-29 | Start / Quick Settings | Start folders with 2×2 preview & drag-drop, customizable Windows Action Center tiles & Win+A quick editor. |
| [txcslm/smooth](https://github.com/txcslm/smooth) | 0 | 4 / 136 | — | 2026-12-29 | Visual / UX | **Paper ASCII style**, left dock, macOS HUD, mechanical clock, right stage, **macOS-style persistent bouncing app icons** for unread notifications. |
| [tomtothetiddy-hub/Drift](https://github.com/tomtothetiddy-hub/Drift) | 0 | 4 / 655 | — | 2026-12-27 | Capture | **Frozen desktop capture editor** with movable vector annotations & in-memory handling, Desktop tile in Alt+Tab, borderless-game capture shortcuts. |
| [doanlong266/smooth](https://github.com/doanlong266/smooth) | 0 | 3 / 286 | — | 2026-12-29 | Scripting | Opt-in **Rhai scripted widgets** with scheduled online feeds, Windows 10 support, browsable Desktop/Downloads in Start. |
| [stevenxoyo/smooth](https://github.com/stevenxoyo/smooth) | 0 | 3 / 136 | — | 2026-12-29 | Productivity | Opt-in local **Classic Outlook calendar** data source. |
| [hamptik/smooth](https://github.com/hamptik/smooth) | 0 | 4 / 542 | — | 2026-12-28 | Gaming / Telemetry | `monitor/` helper: **Strata profiles**, hardware gauges, **game FPS frame counter**, >90 °C thermal red warnings. |
| [sabinoprograma/smooth](https://github.com/sabinoprograma/smooth) | 0 | 6 / 0 | `v0.7.1` (2026-12-29) | 2026-12-29 | Polish / Vertical | **Phone Link HUD**, 2-column vertical tray in 40 px upright bar, dynamic slot shrinking to 22 px, 80 ms instant hover previews (on `0.7.1`). |
| [Ririka04/smooth](https://github.com/Ririka04/smooth) | 0 | 2 / 0 | — | 2026-12-29 | Visual | **Multi-glass Bento Start Menu**, inline status net speed, **PixelPerch-style music player** (on `0.7.1`). |
| [Aluokaking/smooth](https://github.com/Aluokaking/smooth) | 0 | 12 / 0 | `v0.7.1-liquid-glass.1` (2026-12-29) | 2026-12-29 | Glass / Search | **Atrium D3D11 refraction** with per-screen glass & static saver mode, centered **Spotlight** launcher (40% work area) with optional full Start (on `0.7.1`). |
| [andrejsstepanovs/smooth](https://github.com/andrejsstepanovs/smooth) | 0 | 9 / 542 | — | 2026-12-27 | Voice / STT | **`crates/stt`**: native **speech-to-text** clipboard-only workflow using default Windows mic, microphone selector tile, flat 2D bar. |
| [tongtongsucho/smooth](https://github.com/tongtongsucho/smooth) | 0 | 1 / 542 | — | 2026-12-27 | Search / Math | **Scientific calculator**, unit/base converter, and date math in search. |
| [jomski77/smooth](https://github.com/jomski77/smooth) | 0 | 9 / 653 | — | 2026-12-27 | Audio | Configurable **taskbar audio visualizer** with performance & edge-padding controls. |
| [atostivint/smooth](https://github.com/atostivint/smooth) | 0 | 12 / 542 | — | 2026-12-27 | AI Limits | **Antigravity, OpenCode Go, Mistral Vibe** limits & API budgets, OpenCode session pill, **beat-synced music wave**. |
| [Snaa-aake/smooth](https://github.com/Snaa-aake/smooth) | 0 | 27 / 542 | `v0.6.0` (2026-12-28) | 2026-12-28 | Media / Bar | Movie posters, GPU & camera bar indicators, French l10n, fork updater. |
| [putman-technologies/PutmanSmooth](https://github.com/putman-technologies/PutmanSmooth) | 0 | 61 / 542 | — | 2026-12-27 | Security | Pre-implementation security/privacy audit, **signed update manifest + Authenticode**, policy-governed opt-in recording, hardened IPC. |
| [Azaki12/smooth](https://github.com/Azaki12/smooth) | 0 | 56 / 542 | `v0.13.0` (2026-12-29) | 2026-12-29 | Security | Encrypts all persisted state, atomic key init race fix, safe-never-overwrite-corrupt-data guarantees. |
| [wy122804912/smooth](https://github.com/wy122804912/smooth) | 0 | 8 / 0 | `v0.7.1` (2026-12-29) | 2026-12-29 | Productivity | Hover-expand recent items for **Zed, VS Code & Remote Desktop**, Jump Lists fallback, direct Bluetooth pair/connect/disconnect, HTML release fallback for GitHub rate limits. |
| [Dago0025/smooth](https://github.com/Dago0025/smooth) | 0 | 62 / 542 | `v0.6.10` (2026-12-29) | 2026-12-29 | Productivity | **Google Calendar & Google Tasks**, dedicated **Chats tab**, larger Start & Home panels, battery-click power panel, Italian l10n. |
| [sandroramosjr/smooth](https://github.com/sandroramosjr/smooth) | 0 | 11 / 0 | `v0.7.1-fork.1` (2026-12-29) | 2026-12-29 | Wallpaper / UX | DWM desktop peek on wallpaper hover, long-press wallpaper gallery, desktop toggle on wallpaper island, media player focus, Portuguese l10n (rebased on `0.7.1`). |
| [sev7eny/smooth](https://github.com/sev7eny/smooth) | 0 | 12 / 542 | `zh-cn-0.6.0-1` (2026-12-28) | 2026-12-29 | AI Limits | Multi-account **Antigravity + Codex** quotas with **concentric dual-ring icon**, **Tripo credits**, manual subscription expiry tracking. |
| [processor62035-wq/smooth-kor](https://github.com/processor62035-wq/smooth-kor) | 0 | 14 / 653 | `v0.5.0` (2026-12-26) | 2026-12-27 | AI Bridge | **ChatGPT web usage bridge** (browser extension + native host installer in `integrations/`), inline Korean IME. |
| [Scramblrrrr/Smooth-Ember](https://github.com/Scramblrrrr/Smooth-Ember) | 0 | 3 / 542 | `ember-6` (2026-12-29) | 2026-12-29 | GitHub / Bar | Counts GitHub activity **across branches and forks**, Home-only bar option, editor demo. |
| [loggzix/smooth](https://github.com/loggzix/smooth) | 0 | 3 / 542 | `v0.6.0-explorer-blur` (2026-12-27) | 2026-12-28 | Visual | Bundles **ExplorerBlurMica 2.1.0** integration + draggable Settings popup with remembered position & Apply button. |
| [dexterfire/smooth-plus](https://github.com/dexterfire/smooth-plus) | 0 | 5 / 542 | — | 2026-12-28 | Visual | **8 luxury skins**, 6 motion presets, crisp borders, unified bar modes, shadow toggle, corner anchors. |
| [JeerasakAnanta/smooth](https://github.com/JeerasakAnanta/smooth) | 0 | 5 / 542 | — | 2026-12-29 | Hotkeys | **Configurable global shortcuts** (including opening window switcher & path-like app IDs), air quality, Thai README. |
| [haxllo/smooth](https://github.com/haxllo/smooth) | 0 | 19 / 542 | — | 2026-12-29 | Visual | **Neutral glass shader lens**, backdrop-adaptive text palette, outside-click panel dismissal. |
| [SpyrosMarousis/smooth](https://github.com/SpyrosMarousis/smooth) | 0 | 21 / 542 | — | 2026-12-28 | UX Tweaks | Visible slide-away hide animation, skip button in music pill, edge glow toggle, bottom-right show desktop corner. *(Largely merged/superseded in 0.7.0.)* |
| [smith-dog/smooth](https://github.com/smith-dog/smooth) | 0 | 5 / 653 | — | 2026-12-26 | UX Tweaks | Hide Quit menu item option, hide greeting/empty pill, Hibernate, Chinese. *(Most merged into 0.7.0.)* |
| [OlehDo27/smooth](https://github.com/OlehDo27/smooth) | 0 | 4 / 668 | `v0.5.0` (2026-12-28) | 2026-12-28 | Start / Bar | 3-size tiles, categories, single-file installer, quit-from-settings-only guard, notification chat jump. |
| [ESPWater/smooth](https://github.com/ESPWater/smooth) | 0 | 4 / 542 | — | 2026-12-28 | Glass / UX | *Cove*: Vivid glass, centered apps, local search, guarded taskbar recovery, rapid Alt+Tab fixes. |
| [moax342/smoother](https://github.com/moax342/smoother) | 0 | 2 / 653 | `v0.5.2` (2026-12-26) | 2026-12-26 | Layout | Arrange every taskbar tile in Settings, centered app menu, keyboard language beside Wi-Fi. |
| [stackShamim/smooth](https://github.com/stackShamim/smooth) | 0 | 2 / 3 | — | 2026-12-29 | Packaging / Fix | Scoop bucket manifest + install docs, case-insensitive notification sender matching with app display name fallback (your local `fork` remote). |

---

## 3. Deep Review by Theme

### 3.1 Flagship Community Editions

#### `Walifun/Smooth-U` (109★ · 36 ahead / 5 behind · `v0.7.0`)
- **Scale:** 160 files touched (`crates/core`: 58, `crates/shell`: 37, `crates/platform`: 21, `crates/compose`: 13, `docs`: 11, `.github`: 3).
- **Key Commits:** `3705199` (2026-12-26, Chinese l10n & Start folders), `c04d5f5`, `299bc89`, `cd18996` (upstream v0.5.0 merge); actively synced onto **v0.7.0** with x64 + ARM64 builds.
- **Standout Features:**
  - **D3D11 Liquid Glass** with local region capture and **8 tunable optical parameters** (`docs/liquid-glass.md`).
  - **Dynamic ("灵动") spring deformation** usable across all background modes.
  - **Compact status bar** that remains visible while the main bar auto-hides.
  - **China ecosystem:** QQ/WeChat/DingTalk tray-flash alerts (clicking QQ focuses logged-in client), NetEase Cloud Music playback mode/volume/independent visualizer, Chinese lunar festivals & solar terms.
  - **Signed backup update mirror** + high-priority logon startup toggle + persistent notification mode.
- **Upstream Status:** Synced with `0.7.0`. Its **Liquid Glass D3D11 shader**, **compact always-visible status bar**, and **persistent notification mode** are top porting candidates.

#### `by-sonic/smooth-ru` (34★ · 62 ahead / 0 behind · `v0.13.0`)
- **Scale:** 220 files (`crates/core`: 64, `crates/platform`: 33, `crates/pack`: 20, `crates/shell`: 17, `.github`: 5, `crates/compose`: 4).
- **Key Commits:** `3d6032c`, `25b1c4d`, `6709f7a`, `a4de036` (2026-12-28).
- **Standout Features:**
  - **Mac Style mode:** one-click **SF Pro** font fetch from Apple's servers, Mac cursors, optional system-wide Windows font switch.
  - **Red unread badge circles** with counts on app icons.
  - **Minimize-to-own-icon** window animation.
  - Built-in **packaging crate** (`crates/pack`) and complete Russian documentation/UX.
- **Upstream Status:** `behind=0` (fully synced with `0.7.1`). Strong reference for **minimize-to-icon animation** and **optional SF Pro / cursor theming**.

#### `basarersek/smooth` (7★ · 122 ahead / 0 behind · `v0.12.0`)
- **Scale:** 300 files (`crates/compose`: 78, `crates/core`: 62, `.github`: 4).
- **Key Commits:** `2e2e586`, `c398ae9`, `532e147`, `9fc17b4` (2026-12-25).
- **Standout Features:** Live edge-bending glass, **alarms & reminders**, **shutdown timer**, cover-art-derived dynamic colors, calendar time travel, slide-out list row dismissal, clear button, silent unattended auto-updates, power modes hidden when unavailable, new logo.
- **Upstream Status:** `behind=0` (fully synced with `0.7.1`). Its **edge-bending glass**, **alarms / shutdown timer**, and **cover-color theming** remain unmerged upstream.

#### `123gg456atonix/smooth` (4★ · 59 ahead / 542 behind · `v0.6.0-fork.3.3`) & `RuslanAdyghe/smooth-liquid-glass` (3★ · 166 ahead / 3 behind · `v0.7.0-light.1`)
- **Lineage:** `RuslanAdyghe/smooth-liquid-glass` (*Smooth Light*) builds directly on `123gg456atonix/smooth` (sharing base commits `e80b8cd`, `9cb9a10`, `8630da0`, `8bd8632`) and rebases onto `0.7.x`.
- **Scale:** `RuslanAdyghe`: 161 files (`crates/core`: 62, `crates/shell`: 36, `crates/platform`: 29, `crates/compose`: 9, `crates/motion`: 2).
- **Standout Features:** Lightweight Liquid Glass (shader/GPU cost optimizations), **Wallpaper Engine** integration, **Spotify SMTC**, elevated tray handling, **Steam downloads on bar**, **top-of-screen notifications**, **Quick Settings music player**, **T3 Code chat**, grouped settings pages, backdrop shadow/radius/opacity toggles, minimized window preview cross-fade with album-art fallback.
- **Upstream Status:** Very fresh (`behind=3`); excellent curated aggregator of community visual & quality-of-life work.

---

### 3.2 Cross-Platform Ports

| Platform | Fork | Backend / Highlights | Files / Crates |
|---|---|---|---|
| **Linux (Fedora / KDE Plasma 6)** | [calebtrueman/Linden](https://github.com/calebtrueman/Linden) (`v0.7.0`) | Full Wayland desktop shell replacing `plasmashell`; ships **RPM**, lock & login screen, KDE theme sync, ~110 MB RAM, 0.03% idle CPU. | 180 (`crates/shell`: 48, `platform`: 40, `scene`: 6) |
| **Linux (Wayland + X11)** | [Elasfari/smooth](https://github.com/Elasfari/smooth) (`linux-0.6.0-preview.1`) | Pure-Rust Wayland & X11/XWayland compositor port with Linux CI render previews. | 65 (`crates/platform`: 25, `shell`: 25, `compose`: 11) |
| **Linux (NixOS)** | [SannyGrooves/smooth-Linux-](https://github.com/SannyGrooves/smooth-Linux-) | Linux crate + NixOS module & session test harness. | 53 (`crates/linux`: 19, `core`: 16, `nix`: 8) |
| **macOS (Swift/AppKit)** | [IrfanNG/smooth](https://github.com/IrfanNG/smooth) | Native Swift/AppKit MVP, universal `arm64+x86_64` CI build, headless `--render-previews`. | 51 (`macos/`: 50, `.github`: 1) |
| **Windows 10** | [mechugo/smooth](https://github.com/mechugo/smooth) | Rebased on `0.7.1` (`behind=0`), desktop corner strip, non-blocking icon lookup. | 57 (`crates/core`: 40, `shell`: 13, `platform`: 3) |
| **Windows 10 + Explorer-less** | [grogroningem-code/smooth](https://github.com/grogroningem-code/smooth) | `--shell` mode launches *in place of Explorer* with custom desktop, selection box & wallpaper. | 22 (`crates/platform`: 14, `shell`: 6) |
| **Windows 10** | [GRSdzn/smooth-win10](https://github.com/GRSdzn/smooth-win10) | Portable profile, reversible taskbar replacement, animated auto-hide. | 181 (`crates/shell`: 55, `docs`: 37, `platform`: 21) |

*(Additional Win10 forks with smaller diffs: `DonatGula/smooth_w10`, `ishyv/smooth`, `23xjzjdfqif123175/smooth-win10`, `codelyfe/smooth`, `officialpriyam/smooth`, `waleedbutt085/smooth`, `abdul-muqeet2k/smooth-windows10`, `monsterYTR4321/smooth`.)*

---

### 3.3 Major Shell, Window Management, File Explorer & Suite Forks

- **[Timidis1/clearpane](https://github.com/Timidis1/clearpane)** (1★, 80 ahead, `v0.5.0`): Transforms Smooth into a mini OS shell with its own **File Explorer**, **Task Manager**, **Settings app**, and **desktop context menu**.
- **[tdw46/smooth](https://github.com/tdw46/smooth)** (184 ahead): Adds **spring-animated native window snapping/tiling with size recovery**, `rustyfiles` folder routing (`vendor/`: 25 files), Mission Control architecture plan, and guarded End Task from Alt+Tab.
- **[MMETehrani/smooth-pro](https://github.com/MMETehrani/smooth-pro)** (1★, 59 ahead, `v0.6.0-pro.1`): True **macOS Dock cosine-bell fisheye magnification**, **Google Calendar & Tasks OAuth**, **Recycle Bin** on bar, clipboard categories/notes, Magnifier slider, recent bar apps, Jalali calendar.
- **[surith-1408/smooth](https://github.com/surith-1408/smooth)** (2★, 80 ahead, `v1.2.1`): **Wide window switcher** with window-shaped previews, **drag windows out of switcher to split-screen**, pointer icon highlight, contextual panel anchoring.
- **[richthej/smooth](https://github.com/richthej/smooth)** (12 ahead): Modular extra crates (`crates/files`: 15, `crates/desk`: 11, `crates/kit`: 9) adding **file explorer, desktop wallpapers & desktop widgets**, screen swap, fullscreen video window move.
- **[0xp47/smooth](https://github.com/0xp47/smooth)** (9 ahead / 3 behind): *Smooth Files*, desktop widgets & menus, Gemini AI, glass System/Display UI, hardened updates.
- **[pmwork-personal/smooth-glass](https://github.com/pmwork-personal/smooth-glass)** (41 ahead, `v2026.12.3`): Live edge-bending glass + black glass, draggable tray icons, **Arke + Everything** file search.
- **[IcekingJason/Velour](https://github.com/IcekingJason/Velour)** (12 ahead, `v0.6.1-alpha.1`): Dedicated **standalone Search panel & bar Search box** inspired by late-2026 Windows 11 Search, alias quick-launch tiles, Everything search, unit conversion, and `PERFORMANCE.md` budgets.
- **[Pedrohcbx/smooth-mex](https://github.com/Pedrohcbx/smooth-mex)** (172 ahead, `v0.6.0`): Adds a `companion/` project (24 files), Explorer-less taskbar recovery, manual-only updates.
- **[pabloescobar-reborn/smooth](https://github.com/pabloescobar-reborn/smooth)** (317 ahead, `v0.11.0`): Largest commit count — combines dozens of upstream PR fixes (IME editing, calculator comma parsing, price-vs-time quick add, admin window restore, click forwarding).
- **[nicoalenuo/smooth](https://github.com/nicoalenuo/smooth)** (223 ahead): Intentionally stripped-down fork (drops clipboard/web search/to-dos) adding tile reordering, dedicated music panel, show-all-tray-icons, NVIDIA tray recovery, notification dot next to clock.

---

### 3.4 AI, CLI, Email, Notes & Productivity Forks

- **[davekg8/smooth](https://github.com/davekg8/smooth)** (12 ahead, `v0.11.2`): Built-in **Claude / Gemini chat** with voice, screenshots, saved conversations, model picker, **computer-use (PC control)** in 0.9.0+, and left/right screen-edge islands.
- **[qarlus/smooth](https://github.com/qarlus/smooth)** (9 ahead, `v0.6.100`): Introduces **`smoothctl` CLI** (`crates/ctl`) for scripting & AI agents, T3 Code island, API credits remaining, remote server agents, private repo commit counter, to-dos with links.
- **[jamez243/smooth](https://github.com/jamez243/smooth)** (1★, 63 ahead / 0 behind, `v0.7.2003`): Multi-provider AI models, standalone Settings window with color wheel, per-screen bar height/size, automated workflow merging non-conflicting upstream releases.
- **[ahmedebaya/smooth](https://github.com/ahmedebaya/smooth)** (6 ahead / 0 behind, `v0.7.102`): **Obsidian-connected Quick Notes**, top-pill Dynamic Island notifications, **two-way Google Calendar sync**, opt-in **Antigravity CLI** polling.
- **[Lonivxy/smooth](https://github.com/Lonivxy/smooth)** (13 ahead): **Gmail OAuth inbox** (categories, mark-all-read, verification-code copy, pooled HTTPS batching, new-mail alerts) + **local TOTP widget** + Liquid Glass motion.
- **[TRoetz/smooth](https://github.com/TRoetz/smooth)** (7 ahead, `v0.7.0`): Built-in **chat, Markdown renderer, Mermaid diagrams, and editor**.
- **[icadux/smooth](https://github.com/icadux/smooth)** (32 ahead, `v0.9.0`): **Claude chat in Home panel**, Claude Code session/week side-by-side limits, cache cleaner, Game Mode tile.
- **[nsmao-com/nice-smooth](https://github.com/nsmao-com/nice-smooth)** (109 ahead, `v0.6.20`): **Magpie** AI quotas/balances/provider routing, full notifications in Home, global custom tint, localized font family search.
- **[atostivint/smooth](https://github.com/atostivint/smooth)** (12 ahead): **Antigravity, OpenCode Go, and Mistral Vibe** AI limits, OpenCode session pill, beat-synced music wave.
- **[ridvanaslan0/smooth](https://github.com/ridvanaslan0/smooth)** (1★, 1 ahead / 0 behind): Clean, minimal PR-ready commit (`049f601`) adding **OpenCode** to AI plan limits on `0.7.1`.
- **[sev7eny/smooth](https://github.com/sev7eny/smooth)** (12 ahead, `zh-cn-0.6.0-1`): Multi-account **Antigravity + Codex** quotas with concentric dual-ring bar icon, **Tripo** credits, manual subscription expiry tracker.
- **[processor62035-wq/smooth-kor](https://github.com/processor62035-wq/smooth-kor)** (14 ahead, `v0.5.0`): **ChatGPT web usage bridge** with browser extension + native host installer (`integrations/`).
- **[Dago0025/smooth](https://github.com/Dago0025/smooth)** (62 ahead, `v0.6.10`): **Google Calendar & Google Tasks**, dedicated Chats tab.
- **[stevenxoyo/smooth](https://github.com/stevenxoyo/smooth)** (3 ahead): Opt-in local **Classic Outlook calendar** source.
- **[sufiyaanEX/smooth](https://github.com/sufiyaanEX/smooth)** (1★, 4 ahead, `v0.6.1-lockin`): **Lock In** study planner tab + calendar integration + floating bar task pill.
- **[doanlong266/smooth](https://github.com/doanlong266/smooth)** (3 ahead): Opt-in **Rhai scripted widgets** with scheduled online feeds + browsable Desktop/Downloads in Start.
- **[andrejsstepanovs/smooth](https://github.com/andrejsstepanovs/smooth)** (9 ahead): `crates/stt` native **speech-to-text** clipboard workflow + mic selector tile.
- **[tongtongsucho/smooth](https://github.com/tongtongsucho/smooth)** (1 ahead): **Scientific calculator**, unit/base converter, and date math.
- **[Delido/smooth](https://github.com/Delido/smooth)** (12 ahead, `v0.11.0`): **`winget` app updater island**, recent VS Code folders, **LAN file sharing**, Aurora effect.
- **[wy122804912/smooth](https://github.com/wy122804912/smooth)** (8 ahead / 0 behind, `v0.7.1`): Hover-expand recent items (**Zed, VS Code, RDP**), direct Bluetooth pairing, HTML fallback updater when GitHub API rate-limits.

*(Other smaller AI-limit forks: `GaBoron/smooth`, `ahmthn/smooth`, `callmedinh-bmt/smooth`, `AledSouza/smooth`, `ihyeonjun/smooth`, `Mavenara/smooth`, `MaTaReaL/smooth`, `simai1/smooth`, `Notme08/smooth`, `jkl705/smooth`, `sijingl2019/smooth`, `jdmx0/smooth`, `OHTIJBLEA/smooth`, `Hassan1503/smooth`.)*

---

### 3.5 Glass, Themes, Capture, Audio & Media Forks

- **[Vishy-MK/smooth](https://github.com/Vishy-MK/smooth)** (7 ahead): Built-in **MP4 screen recorder** (pause, mic toggle, accent border, elapsed timer) + screenshot drawing editor.
- **[tomtothetiddy-hub/Drift](https://github.com/tomtothetiddy-hub/Drift)** (4 ahead): **Frozen desktop capture editor** with movable vector annotations + borderless-game capture shortcuts.
- **[Aluokaking/smooth](https://github.com/Aluokaking/smooth)** (12 ahead / 0 behind, `v0.7.1-liquid-glass.1`): **Atrium D3D11 refraction** with per-screen glass & static saver mode + centered **Spotlight** launcher.
- **[Ririka04/smooth](https://github.com/Ririka04/smooth)** (2 ahead / 0 behind): **Multi-glass Bento Start Menu**, inline status net speed, **PixelPerch-style music player**.
- **[txcslm/smooth](https://github.com/txcslm/smooth)** (4 ahead): **Paper ASCII style**, mechanical clock, left dock, macOS HUD, right stage, persistent **bouncing app icons** on unread notifications.
- **[Falmz/Opal](https://github.com/Falmz/Opal)** (28 ahead, `v0.7.20`): **BatteryHub**, **Wallpaper Engine themes**, RGBA palette editor, WE-matched taskbar icon styling.
- **[dexterfire/smooth-plus](https://github.com/dexterfire/smooth-plus)** (5 ahead): **8 luxury skins**, 6 motion presets, unified bar modes, corner anchors.
- **[haxllo/smooth](https://github.com/haxllo/smooth)** (19 ahead): Neutral glass shader lens + backdrop-adaptive text palette.
- **[loggzix/smooth](https://github.com/loggzix/smooth)** (3 ahead, `v0.6.0-explorer-blur`): Bundles **ExplorerBlurMica 2.1.0** + draggable remembered Settings popup.
- **[jomski77/smooth](https://github.com/jomski77/smooth)** (9 ahead): Configurable **taskbar audio visualizer** with performance & edge-padding controls.
- **[Santatech3804/smooth](https://github.com/Santatech3804/smooth)** (13 ahead): **Browser extension** listing every playing tab, auto-offer switching to newly connected headphones, dual-output sound test.
- **[Pancer101/smooth](https://github.com/Pancer101/smooth)** (105 ahead / 0 behind, `v0.6.2`): Animated **top notification island with countdown ring & stacking**, settings-island render preview, Codex thread resolution.
- **[Quadrazld/smooth](https://github.com/Quadrazld/smooth)** (52 ahead, `v1.4.5`): Live **currency & gold rates island** + two-line synced lyrics.
- **[sabinoprograma/smooth](https://github.com/sabinoprograma/smooth)** (6 ahead / 0 behind, `v0.7.1`): **Phone Link HUD**, 2-column upright tray, dynamic slot shrinking to 22 px, 80 ms hover previews.

---

### 3.6 Hardware, Devices, Security & Telemetry Forks

- **[LocketX/smooth-acer-nitrosense](https://github.com/LocketX/smooth-acer-nitrosense)** (3 ahead / 0 behind): `crates/nitro` — **Acer NitroSense** profile switcher in Home & bar button.
- **[AkiVonAkira/smooth](https://github.com/AkiVonAkira/smooth)** (8 ahead / 0 behind): Native **Logitech wireless peripheral & controller battery** reader & bar percentages.
- **[trongandev/smooth](https://github.com/trongandev/smooth)** (6 ahead): **Galaxy Buds3 Pro** controls & Devices island.
- **[Agomy/smooth-extended](https://github.com/Agomy/smooth-extended)** (49 ahead / 0 behind, `v0.7.1+1`): **Per-core CPU graph with per-thread lines**, stacked colored memory bar, clickable process rows.
- **[hamptik/smooth](https://github.com/hamptik/smooth)** (4 ahead): `monitor/` helper — **Strata profiles**, **game FPS frame counter**, >90 °C thermal red warnings.
- **[damian5602/smooth](https://github.com/damian5602/smooth)** (19 ahead, `v0.7.33`): **Steam download rates & ETA** with client icons, Everything search.
- **[troufiniou/smooth](https://github.com/troufiniou/smooth)** (18 ahead / 5 behind): **qBittorrent** bar island (`qui`) + **MeteoAlarm** weather warning feeds.
- **[putman-technologies/PutmanSmooth](https://github.com/putman-technologies/PutmanSmooth)** (61 ahead): Signed update manifest + Authenticode, policy-governed opt-in recording, hardened IPC, formal audit docs.
- **[Azaki12/smooth](https://github.com/Azaki12/smooth)** (56 ahead, `v0.13.0`): Encrypts all persisted state, atomic key init, safe corrupt-file handling.
- **[daxter-morgan/smooth-fork](https://github.com/daxter-morgan/smooth-fork)** (9 ahead, `V1.7`): **Docker containers** island, journal, transcription, privacy-redacted crash reports, 12+ experimental islands.
- **[TheRaidGo/Smooth-for-laptops](https://github.com/TheRaidGo/Smooth-for-laptops)** (68 ahead): Optimized charging indicators, Battery Saver, 4-finger touchpad gestures, Hibernate.

---

## 4. High-Value Features Worth Porting to Upstream (`fursonek/smooth`)

None of the following are in upstream **`0.7.1`** yet and appear well-scoped or strongly validated across multiple forks:

1. **D3D11 Liquid Glass / Refractive Edge-Bending** — `Walifun/Smooth-U`, `RuslanAdyghe/smooth-liquid-glass`, `Aluokaking/smooth`, `basarersek/smooth`, `pmwork-personal/smooth-glass`, `haxllo/smooth`.
2. **`smoothctl` Control CLI for Scripts & Agents** — `qarlus/smooth` (`crates/ctl`).
3. **Built-in MP4 Screen Recorder & Vector Screenshot Editor** — `Vishy-MK/smooth`, `tomtothetiddy-hub/Drift`.
4. **Google Calendar / Tasks & Classic Outlook Sync** — `MMETehrani/smooth-pro`, `Dago0025/smooth`, `ahmedebaya/smooth`, `stevenxoyo/smooth`.
5. **macOS Dock Fisheye Magnification & Minimize-to-Icon** — `MMETehrani/smooth-pro`, `by-sonic/smooth-ru`, `ThanhThien-coder/muot`.
6. **Additional AI Providers (OpenCode, Antigravity, Mistral Vibe, Magpie, Grok)** — `ridvanaslan0/smooth` (clean 1-commit `0.7.1` patch), `atostivint/smooth`, `nsmao-com/nice-smooth`, `sev7eny/smooth`, `jdmx0/smooth`.
7. **Hardware & Peripheral Batteries (Logitech, Galaxy Buds, Acer NitroSense)** — `AkiVonAkira/smooth`, `trongandev/smooth`, `LocketX/smooth-acer-nitrosense`, `pep287/smooth`, `hhormax/MySmooth`.
8. **Taskbar Audio Visualizer** — `jomski77/smooth`.
9. **Per-Core / Per-Thread CPU Graphs & Stacked Memory Bar** — `Agomy/smooth-extended`.
10. **Winget Updates / Steam Downloads / qBittorrent Islands** — `Delido/smooth`, `damian5602/smooth`, `RuslanAdyghe/smooth-liquid-glass`, `troufiniou/smooth`.
11. **Native Speech-to-Text (`crates/stt`) & Rhai Scripted Widgets** — `andrejsstepanovs/smooth`, `doanlong266/smooth`.
12. **Top Notification Island with Countdown Ring & Stacking** — `Pancer101/smooth`, `ahmedebaya/smooth`.
13. **Scientific Calculator / Unit & Base Converter** — `tongtongsucho/smooth`, `IcekingJason/Velour`.
14. **Gmail OAuth Inbox & Local TOTP Widget** — `Lonivxy/smooth`.
15. **Security Hardening (Signed Update Manifests, Authenticode, Full State Encryption)** — `putman-technologies/PutmanSmooth`, `Azaki12/smooth`.

---

## 5. Status Check of the Original 17 Forks (from 2026-12-26)

All 17 forks in [FORKS_REPORT.md](file:///d:/Github-Contributions/smooth/docs/FORKS_REPORT.md) remain active or present as of 2026-12-30:

- **Grew substantially:** `basarersek/smooth` (46→122 ahead, 3→7★, `v0.12.0`), `pabloescobar-reborn/smooth` (44→317 ahead, `v0.11.0`), `nicoalenuo/smooth` (50→223 ahead), `surith-1408/smooth` (37→80 ahead, 0→2★, `v1.2.1`), `jamez243/smooth` (18→63 ahead, 0→1★, `v0.7.2003`), `Snaa-aake/smooth` (7→27 ahead, `v0.6.0`), `X1nDi/smooth` (10→16 ahead, 0→1★, `v0.6.0`), `davekg8/smooth` (5→12 ahead, `v0.11.2`), `sandroramosjr/smooth` (2→11 ahead, `v0.7.1-fork.1`), `jomski77/smooth` (2→9 ahead), `qarlus/smooth` (6→9 ahead, `v0.6.100`), `Pedrohcbx/smooth-mex` (162→172 ahead, `v0.6.0`), `OlehDo27/smooth` (1→4 ahead, `v0.5.0`), `ESPWater/smooth` (1→4 ahead), `SpyrosMarousis/smooth` (18→21 ahead), `moax342/smoother` (1→2 ahead, `v0.5.2`).
- **Unchanged:** `smith-dog/smooth` (5 ahead, last pushed 2026-12-26).

---

## 6. Appendix: Excluded Forks (Non-Feature / Duplicate / Minor)

Of the remaining **~200+ ahead forks** not given full deep-review sections, the vast majority fall into these categories:

| Category | Representative Examples | Reason Excluded |
|---|---|---|
| **Localization-only** (zh-CN, ru, ko, ja, tr, pt, it, th, kh, uk, vi, es) | `whgds1360/smooth`, `0401lucky/smooth`, `XianYuYaaa/smooth-zh`, `outside9527/smooth`, `nefame-dev/smooth-ru`, `alekseevnikita/smooth`, `kazhemons/smooth-RU`, `CoreForgeLabs/smooth`, `THELSY0/smooth`, `YuukiRitoTeng/smooth`, `HelloTsung/smooth_Chinese`, `suprasteen/smooth`, `emmmmmmhah/smooth`, `Gitaoaoao/smooth`, `honyuson/smooth`, `XuBuYuan17/smooth`, `yavasilek/smooth`, `tongpindev/Float`, `vannghia95/smooth`, `mustafawiped/smooth`, `xiwwqk/smooth` | Language packs & font fallbacks (upstream `0.7.0` now ships 40 languages natively). |
| **Upstream-merged / mirrors / fork-of-fork copies** | `Dvoenie/smooth-privacy` (mirrors `basarersek`), `SunJianBai/smooth` (mirrors `Walifun/Smooth-U`), `ziplockkk/smooth-plus`, `Hou-mingyuan/smooth`, `smattoir/smooth`, `li1yknight/smooth`, `StephenSHorton/smooth` | Duplicated commit histories or automated upstream-sync branches. |
| **CI / Build-only / No-update forks** | `zhivkom/Smooth-for-windows-ARM`, `nguyenvantu04/smooth`, `Tunafishcan/smooth`, `ingame4u/smooth`, `hieuvii/smooth1`, `Czyan-cloud/smooth`, `SyperAI/smooth-noupdates`, `edeyow/smooth`, `MohamedBakrr/smooth`, `asidius/smooth`, `BKozarDev/smooth`, `AIMRAN-ai/smooth`, `githply/smooth-ARM` | Workflow files, ARM/portable builds, or update-checker disabling only. |
| **Bugfix-only (no new features)** | `lijq3370/smooth`, `jjayesh364/smooth`, `Arbuzzzzz/smooth`, `lolbudddy6/smooth`, `aymenmerabta5/smooth`, `jayjayrich17/smooth`, `shii1610/smooth`, `Mati718/smooth-fork`, `Sadme69/smooth`, `Kanggod9/smooth`, `khoaihuyn/smooth-vie`, `Wzzz233/smooth`, `Salientekill/smooth`, `x3nnnonn/smooth`, `TuYun0906/smooth` | Targeted tray, Alt+Tab, UAC, game-mode, Wallpaper Engine, or AppBar fixes. |
| **Minor UI / color / spacing tweaks** | `Curstantine/smooth`, `shadsks/smooth`, `Humiao-Li/smooth`, `jyotir07/smooth`, `litentel/smooth`, `ChrisVineyard-abc/smooth-customize`, `slicky120/smooth-windows`, `60000isk/smooth`, `HossamCraft/smooth`, `ali-ben-hammad/smooth`, `ALLENJOE-A/smooth_rust`, `Sekreas/smooth-win11`, `yourma-ko/smooth`, `himalayanyogi/smooth`, `aester-orbitalsystem/smooth_cleanvision`, `StellarSeal/silk`, `kolade22/smooth`, `mobreit97-bit/smooth` | Single-property CSS/glass/tint/icon-size/alignment tweaks or npm shortcut. |
| **Rebrands / opaque bulk uploads** | `ojeshfr/stillbar`, `fettabit/smooth` (*WinTaskX*), `xammen/ButterSmooth`, `mrn1kel21/smooth-bypass`, `gabrielcastagna/Castagna-TaskBark`, `tuannghiak49-byte/smooth-minus-`, `fernanfez00/smooth-Usb-bar`, `ToddynhoSP/smooth`, `itsbrandonvqz/task`, `Nelhar/smooth`, `lichbich/smooth`, `lukasz26671/smooth`, `TheDylanator0/smooth`, `Mashrafi-Zaman/smooth`, `BoesBoes102/smooth`, `lamkln/smooth` | Rebrands or squashed uploads with insufficient commit-level feature separation. |
| **Archived / disabled** | `phanhuynh2606/SmoothX-fork`, `danghoangdong79/smooth`, `ABING1111/smooth` | Could not be compared via GitHub API (archived/disabled). |

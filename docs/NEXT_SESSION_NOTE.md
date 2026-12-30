# Next AI Agent Session Handoff — `Stacked` (`stackShamim/smooth`)

**Date:** 2026-12-30  
**Branch:** `wave0/stacked-0.7.1` (HEAD: `731594f` + pending release docs/tag)  
**Read first:** [AGENTS.md](../AGENTS.md) (§4.6 Pre-Port Validation & Reuse Gate + §5 verification), [FEATURE_LEDGER.md](FEATURE_LEDGER.md), [REBRAND_GUIDE.md](REBRAND_GUIDE.md), [RELEASE_GUIDE.md](RELEASE_GUIDE.md).

---

## Current State (All Verified & Green)

- **Wave 0 & Wave 1 (Done):** Rebased onto `fursonek/smooth` `0.7.1`, full `Stacked` rebrand (`stacked.exe`, `stackedctl.exe`, `STACKED_HOME`), Scoop manifest, `ai-opencode`, `search-everything`, `bar-desktop-drag`, `ai-antigravity`, `bar-window-marks`, `cli-smoothctl`.
- **Wave 2 (ALL DONE & VERIFIED):**
  - `hw-logitech-batt`, `vertical-phonelink`, `prod-obsidian-gcal` (Quick Notes only; GCal dropped)
  - `telemetry-cpu-mem` (`a72d8ff`, `434df5e`) — stacked memory bar + per-core dual-thread CPU graph
  - `mac-minimize-badge` (`76319b8`) — Upstreamed (already in `0.7.1`)
  - `time-alarms-shutdown` (`8fa2066`, `d183ea6`) + alarm snooze wired (`27d7504`)
  - `apps-recent-bt` (`052eca5`, `8a57e49`) — Zed/VS Code/RDP recent jump lists
  - `telemetry-dashboard` (`9dbb320`, `61605d9`) — full-screen 5-panel hardware dashboard + portrait `Summary`/`Details` toggle + `Settings → Islands → Meter panel` + `Task Manager button` toggle (`bar.task_manager`, `2bddaa6`)
  - `notif-top-island` (`da90f3c`, `18b0991`, `196babb`, `2bddaa6`, `9629f61`, `d830a94`) — **single unified pill component** across `TopCenter` and all 4 corners (ready for future `BottomCenter`), `Animation` picker (`Spring`/`Drop`/`Slide`/`Pop`, default `Spring`), `Countdown ring`, `×` dismiss, flush-edge anchor alignment, global `cfg.look.corners` & `motion.reduced`
- **Bar layout polish (`63e29ea`):** Fixed narrow portrait bar right-clock clipping (`apps_length <= room`) and grown-panel edge crowding (`margin.max(MARGIN)`).
- **Pre-release cleanup (`27d7504`, `731594f`):** Removed dead `State::card()` / `Overlay::card()`, wired `App::ring_snooze()`, cleared all clippy warnings (**0 warnings**), committed `Cargo.lock`.
- **Checks & release build:** `cargo clippy --workspace --all-targets` (0 warnings), `cargo test --workspace` (446 core + 183 shell passed, 0 failed), `cargo build --release`:
  - `target/release/stacked.exe` — **`4.49 MB`**
  - `target/release/stackedctl.exe` — **`0.30 MB`**

## Next Up

1. **Wave 3 Force Multiplier:** `ext-rhai-widgets` (`doanlong266/smooth` — Rhai scripted custom islands, behind `feat-rhai-widgets` Cargo flag).
2. **Optional workflow polish:** Update `.github/workflows/release.yml` for `Stacked` (`stacked.exe`, `stackedctl.exe`, `stacked-arm64.exe`, auto `--prerelease` on `-beta`/`-rc` tags) per [RELEASE_GUIDE.md](RELEASE_GUIDE.md).
3. **Optional small feature:** Add `BottomCenter` notification position (now trivial since all positions share the unified `island.rs` component).

## Rules to Remember

- Follow `AGENTS.md §4.6` Pre-Port Validation & Reuse Gate before porting any fork commit.
- Use repo-local `scratch/` (gitignored) for temp diffs/scripts.
- Verify live on primary screen (`1920×1080`) with `stacked.exe --install` (not `--try`), capture screenshots via `wingmode.exe shot --monitor 0`, attach in `FEATURE_LEDGER.md`, then `--quit`.
- Never push to `origin` (`fursonek/smooth`). Never tag/release unless explicitly asked.

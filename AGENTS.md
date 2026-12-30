# AI Agent Playbook — `Stacked` (`stackShamim/smooth`)

This document defines the rules, architecture, and recurring workflow that **Google Antigravity** (and any other AI coding agent) MUST follow when maintaining **Stacked**, syncing upstream `fursonek/smooth`, and porting features from community forks.

> **Read before editing code:**
> - [docs/FEATURE_LEDGER.md](docs/FEATURE_LEDGER.md) — what is already ported, queued, in progress, or rejected (prevents duplicate work).
> - [docs/REBRAND_GUIDE.md](docs/REBRAND_GUIDE.md) — exact identity/isolation constants for side-by-side coexistence with upstream Smooth.
> - [docs/MERGE_STRATEGY_REPORT.md](docs/MERGE_STRATEGY_REPORT.md) — conflict heatmap & wave rationale across all 233+ feature forks.

---

## 1. Repository Remotes & Branch Model

| Remote | Repo | Purpose |
|---|---|---|
| `origin` | `fursonek/smooth` | Upstream (never push here; rebase periodically) |
| `fork` | `stackShamim/smooth` | Our rebranded fork |

- **One feature = one branch** (`feat/<slot>-<short-name>`), branched off our current `main`.
- **Never** `git merge` whole community forks into `main`. Over 80% of forks edit the same hub files (`app.rs`, `config.rs`, `settings.rs`, `state.rs`, `bar.rs`), and 77% are pre-`0.7.0`.
- **Never** commit `.cache/`, `scratch/`, or `docs/assets/forks/` (all are in `.gitignore`).
- **Temp scripts & diffs:** Use the repo-local `scratch/` subdirectory (`d:\Github-Contributions\smooth\scratch\`, gitignored) to store and run temporary scripts or downloaded diffs — **not** Antigravity's app-data scratch directory.

---

## 2. Core Engineering Rules (Minimal-Seam Architecture)

To keep upstream rebases fast and preserve Smooth's ~4 MB binary and near-zero idle CPU:

1. **95% isolated code:** Put each ported feature in its own module (`crates/shell/src/features/<name>.rs`, `crates/core/src/<name>.rs`, etc.) or its own workspace crate (`crates/<name>/`) when it brings new dependencies or a companion binary.
2. **1–3 line seams in hub files:** In high-conflict files (`crates/shell/src/app.rs`, `crates/core/src/config.rs`, `crates/shell/src/views/settings.rs`, `crates/shell/src/state.rs`, `crates/shell/src/views/bar.rs`, `crates/shell/src/input.rs`, `crates/shell/src/acts.rs`, `crates/shell/src/render.rs`), only add a minimal hook/registration delegating to the isolated module.
3. **Backward-compatible config:** Every new setting goes inside its own sub-struct with `#[serde(default)]` so existing configs never fail to parse.
4. **Default `off`, zero idle cost:** New features default to disabled. While disabled or hidden, they MUST NOT spawn polling loops, network requests, or background threads.
5. **Cargo feature flags for heavy deps:** Gate large/optional capabilities (`feat-liquid-glass`, `feat-rhai-widgets`, `feat-screen-record`, `feat-stt`, `feat-google-sync`, `feat-gmail`, `feat-ai-chat`, `feat-ctl`) so the default build stays lean.
6. **English-first strings:** Add UI text in English only (let other languages fall back). Do **not** edit all 40 `crates/core/src/lang/*.txt` files during feature ports — that causes 54–56% merge conflicts.
7. **Privacy & security:** No telemetry, no hidden network calls. Any feature contacting the network must be explicitly opt-in and documented.
8. **Prefer Rhai scripts over one-off Rust islands:** Once `feat-rhai-widgets` lands, implement simple info-display islands (currency rates, Docker count, qBittorrent status, GitHub counters) as Rhai scripts instead of hardcoding new Rust modules.

---

## 3. Rebrand & Side-by-Side Isolation Rules

Our fork uses its own identity (see [docs/REBRAND_GUIDE.md](docs/REBRAND_GUIDE.md)) so it can be **built, installed, updated, configured, and run without colliding with upstream `fursonek/smooth`**.

**Non-negotiable invariant:**
- **NEVER** rename `Shell_TrayWnd` in `crates/platform/src/tray.rs` — Windows requires that exact class name for tray icon discovery.
- Keep `LICENSE` (GPL-3.0) and upstream attribution intact.
- Keep `updater` pointing ONLY to `stackShamim/<repo>` (never `fursonek/smooth`), so our binary never overwrites itself with upstream releases.

---

## 4. Continuous Fork-Sync & New-Feature Discovery Protocol

Because community forks continuously ship new features, run this loop whenever checking for updates:

1. **Refresh fork data incrementally** (uses `.cache/forks_analyzer/`, so unchanged forks cost **0 compare API calls**):
   ```powershell
   python scripts/analyze_forks.py --download-images
   ```
   Outputs:
   - `docs/forks_report_<YYYY-MM-DD_HHMM>.md` (bulleted features + local inline screenshots)
   - `docs/forks_report_<YYYY-MM-DD_HHMM>.html` (standalone interactive HTML with embedded WebP thumbnails)
   - `.cache/forks_analyzer/forks_snapshot_<YYYY-MM-DD_HHMM>.json` (machine-readable diff source)
2. **Diff against [docs/FEATURE_LEDGER.md](docs/FEATURE_LEDGER.md):**
   - Skip any fork+SHA already marked `Ported`, `Upstreamed`, or `Rejected`.
   - If an already-tracked fork pushed a **new feature commit** not in our ledger, add a new row or bump the slot's candidate notes.
3. **One winner per feature slot:** If 3 forks implement the same idea, pick the cleanest, freshest (lowest `behind_by`), smallest-diff winner. Record rejected duplicates in the ledger so future agents do not re-evaluate them.
4. **Inspect patches without cloning dozens of repos:**
   ```powershell
   # Compare a fork against upstream main
   gh api "repos/fursonek/smooth/compare/main...<owner>:<branch>" -H "Accept: application/vnd.github.diff"
   # Or inspect one specific commit
   gh api "repos/<owner>/<repo>/commits/<sha>" -H "Accept: application/vnd.github.diff"
   ```
5. **Check upstream first:** Always inspect `origin/main`'s `CHANGELOG.md` before porting — if upstream already shipped the feature, rebase onto `origin/main` instead of porting a fork copy.
6. **Pre-Port Validation & Reuse Gate (MANDATORY before editing code):**
   - Before porting ANY fork commit, audit what the fork actually changes versus what `0.7.1` already ships (existing views, configs, enums, timers, and overlay surfaces).
   - If the feature overlaps an existing component (e.g., `views/note.rs`, `alerts`, `look.speed`, `general.size`), **extend the existing native component/config** instead of creating a parallel duplicate module or duplicate settings.
   - Only add new code/config fields for genuinely missing capabilities — review conflicts first, then implement cleanly with minimal seams.

---

## 5. Mandatory Feature-Port Verification Gates

Before merging any feature branch into `main` or marking a ledger row `Ported`:

1. `cargo fmt --check`
2. `cargo clippy --all-targets` (no new warnings in touched code)
3. `cargo test --workspace` (include unit tests for new `crates/core` logic)
4. `cargo build --profile fast` (outputs `target/fast/stacked.exe` and `target/fast/stackedctl.exe`)
5. **Live per-feature visual verification via `/wingmode`:**
   - **Always stop any old running instance first** (`stacked.exe --quit`, wait 2s) so the single-instance mutex never leaves an older build running when launching the new exe.
   - Install/update and launch the build with **`--install`** (instead of `--try`) in a persistent daemon session (`Start-Process -FilePath "...\target\fast\stacked.exe" -ArgumentList "--install" -Wait` with `IsDaemon: true`) so the shell job object does not kill it early.
   - **Always open/verify on the main (primary) screen** (not a secondary monitor). On multi-monitor setups, check `wingmode` screenshot dimensions (`1456×819` landscape = primary; `819×1456` portrait = secondary) and interact with the primary monitor's bar directly.
   - **Capture ALL related surfaces of every feature** — not just the Settings page! Include the bar island, open panel/card, Start/Home integration, active/toggled state, and CLI output where applicable.
   - Capture each screenshot via `wingmode:look` (`screenshot: true`), open and inspect it directly (`read_file`), and **cross-match** what is visible against the feature's spec (zero clipping, overlap, missing labels, or regressions; Windows taskbar untouched).
   - If a feature requires hardware/external setup (e.g. Logitech HID++ device, Phone Link, Obsidian vault), verify its Settings page, toggled-on controls, and empty/unconnected panel state, and note the exact prerequisite.
   - **Save & attach verified screenshots into [docs/FEATURE_LEDGER.md](docs/FEATURE_LEDGER.md)** under `docs/assets/verified/<slot>/<name>.jpg` so future reviewers and humans have visual proof next to each ledger entry.
   - Clean up any test state (`stackedctl focus stop`, restore temporary toggles, remove test to-dos) and shut down cleanly with `stacked.exe --quit` (unless the user is actively inspecting it).
6. **Document exact manual-test paths ("Where to Find It"):**
   - In every PR/summary report and in [docs/FEATURE_LEDGER.md](docs/FEATURE_LEDGER.md), list the **exact navigation path** for each feature (Settings page → section → toggle/control, island name, shortcut, CLI command, or prerequisite) so a human tester can verify it immediately without digging through the app.
7. Update [docs/FEATURE_LEDGER.md](docs/FEATURE_LEDGER.md) with exact `source fork`, `commit SHA`, `Cargo flag`, `where to find`, and `status`
8. Note any notable **binary size delta** or **idle CPU / background thread** impact in the PR/commit message

---

## 6. Commit Message Convention

Every commit made by an AI agent MUST follow this concise Conventional Commits structure so `git log` stays searchable across upstream rebases and multi-fork ports:

```text
<type>(<scope>): <imperative summary, <= 72 chars, no trailing period>

<optional short body: WHY the change was made, key trade-offs, or gotchas>

Slot: <FEATURE_LEDGER slot id, e.g. ai-opencode>
Source: <owner/repo@<short-sha> (for ported features/fixes)>
Cargo-Flag: <feature flag or core>
Impact: <binary size delta / idle CPU / background threads, if relevant>
Verified: <commands run, e.g. cargo fmt --check, cargo test --workspace, stacked --install>
```

- **Allowed `<type>` values:** `feat`, `fix`, `refactor`, `perf`, `docs`, `chore`, `build`, `ci`, `test`, `sync` (for upstream rebases), `rebrand`.
- **Recommended `<scope>` values:** feature slot or area (`core`, `shell`, `platform`, `compose`, `scoop`, `rebrand`, `agents`, `scripts`, `ledger`, `wave0`, `ai`, `glass`, `tray`, `start`).
- **Keep one logical change per commit.** Do not mix rebrands, doc rewrites, and feature ports in a single commit.
- **Releases & tags:** **NEVER** create a Git tag, bump release version, or trigger a GitHub release build unless the user explicitly asks for one.

---

## 7. Upstream Rebase & Maintenance Cadence

1. Fetch upstream: `git fetch origin`
2. Rebase our `main` onto `origin/main` on a temporary branch first (`git checkout -b sync/upstream-<ver> main; git rebase origin/main`).
3. Verify all gates (§5) before fast-forwarding `main`.
4. Whenever we build a clean, self-contained improvement (e.g. a bugfix or small isolated feature), consider sending a PR upstream to `fursonek/smooth` — every upstreamed change permanently reduces our maintenance burden.

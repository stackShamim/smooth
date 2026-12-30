# Rebrand & Side-by-Side Isolation Guide

Rebranding our fork lets us **build, install, configure, update, and run our edition alongside upstream `fursonek/smooth`** with zero collisions (separate exe, config folder, mutex, uninstall entry, Start shortcut, IPC message, and updater channel).

> **Note:** Check exact line numbers again right after rebasing onto upstream `0.7.1`, as upstream refactors may shift lines or move strings.

---

## 1. Pick a Brand Identity (Fill In Once Before Editing)

| Token | Upstream (`fursonek/smooth`) | Our Fork (Locked In) |
|---|---|---|
| `<DisplayName>` | `Smooth` | `Stacked` |
| `<bin>` | `smooth` (`smooth.exe`) | `stacked` (`stacked.exe`) |
| `<ENV_HOME>` | `SMOOTH_HOME` | `STACKED_HOME` |
| `<Repo>` | `fursonek/smooth` | `stackShamim/smooth` |
| `<Description>` | `Smooth` | `Stacked — Windows taskbar, Start & island shell (fork of Smooth)` |

---

## 2. Exact Isolation Points in This Repository

Verified against the current workspace via `git grep`:

| # | File | What to Change | Why It Prevents Conflicts |
|---:|---|---|---|
| 1 | [crates/core/src/lib.rs](file:///d:/Github-Contributions/smooth/crates/core/src/lib.rs#L26) | `pub const APP: &str = "Smooth";` → `"<DisplayName>"` | UI branding & app-name references |
| 2 | [crates/core/src/release.rs](file:///d:/Github-Contributions/smooth/crates/core/src/release.rs#L7-L9) | `REPO = "fursonek/smooth"` → `"<Repo>"`, `FILE = "smooth.exe"` → `"<bin>.exe"` (+ update unit tests in the same file & `crates/core/tests/garbage.rs`) | Prevents self-updater from replacing our build with upstream releases |
| 3 | [crates/shell/Cargo.toml](file:///d:/Github-Contributions/smooth/crates/shell/Cargo.toml#L11) | `[[bin]] name = "smooth"` → `"<bin>"` | Separate executable name |
| 4 | [crates/shell/build.rs](file:///d:/Github-Contributions/smooth/crates/shell/build.rs#L5) | `ProductName`, `FileDescription`, `LegalCopyright`, icon (`res/<bin>.ico`), manifest | Windows Explorer / Task Manager identity |
| 5 | [crates/platform/src/util.rs](file:///d:/Github-Contributions/smooth/crates/platform/src/util.rs#L38-L43) | `%LOCALAPPDATA%\Smooth` → `%LOCALAPPDATA%\<DisplayName>`, `SMOOTH_HOME` → `<ENV_HOME>` | Separate `config.toml`, clipboard DB, caches, and logs |
| 6 | [crates/platform/src/web.rs](file:///d:/Github-Contributions/smooth/crates/platform/src/web.rs#L50) | `User-Agent` `"Smooth/"` → `"<DisplayName>/"` | Clean HTTP client identification |
| 7 | [crates/shell/src/guard.rs](file:///d:/Github-Contributions/smooth/crates/shell/src/guard.rs#L77) | `Local\SmoothShell-{id:016x}` → `Local\<DisplayName>Shell-{id:016x}` | Allows running alongside upstream without single-instance collision |
| 8 | [crates/shell/src/win.rs](file:///d:/Github-Contributions/smooth/crates/shell/src/win.rs#L113) | `RegisterWindowMessageW(w!("SmoothShellCall"))` → `"<DisplayName>ShellCall"` | Prevents IPC messages hitting the wrong running instance |
| 9 | [crates/shell/src/install.rs](file:///d:/Github-Contributions/smooth/crates/shell/src/install.rs#L25-L157) | Uninstall key `Software\Microsoft\Windows\CurrentVersion\Uninstall\<DisplayName>`, `Programs\<DisplayName>`, Start Menu `<DisplayName>.lnk`, `<bin>.exe`, `SMOOTH_HOME` check, MessageBox title | Side-by-side install/uninstall in Windows Settings → Installed apps |
| 10 | [crates/shell/src/update.rs](file:///d:/Github-Contributions/smooth/crates/shell/src/update.rs#L107-L222) | Update swap filename & unit test paths (`smooth.exe` → `<bin>.exe`) | Safe in-place self-updates |

### Additional Checks After Rebase onto `0.7.1`
- Check `.github/workflows/*.yml` for artifact names (`smooth.exe`, `smooth-arm64.exe`), release repo checks, and Scoop manifest URLs.
- Check `crates/core/src/config.rs` / `store.rs` / `tray.rs` for any newly added `0.7.x` hardcoded `"Smooth"` paths or autostart task names (`schtasks`).
- Keep attribution to `fursonek/smooth` and the GPL-3.0 `LICENSE` file intact.

---

## 3. Do NOT Change These Names

| Symbol | File | Reason |
|---|---|---|
| `"Shell_TrayWnd"` | `crates/platform/src/tray.rs:273` | Windows requires this exact class name to discover and forward system tray icons |
| `smooth-core`, `smooth-shell`, etc. (workspace crate names) | `crates/*/Cargo.toml` | Optional — leaving internal crate names unchanged avoids unnecessary rebase conflicts across every `use` statement and `Cargo.toml`! |

---

## 4. Verification After Rebranding

- [ ] `cargo build --profile fast` outputs `target/fast/<bin>.exe`.
- [ ] `<bin>.exe --try` starts cleanly alongside an existing `smooth.exe` (or Windows taskbar).
- [ ] Config writes to `%LOCALAPPDATA%\<DisplayName>\` (not `%LOCALAPPDATA%\Smooth\`).
- [ ] `cargo test --workspace` passes (including release URL parsing tests in `crates/core/src/release.rs`).
- [ ] Windows Task Manager & Properties show `<DisplayName>` (not `Smooth`).

# Release Guide — `Stacked` (`stackShamim/smooth`)

Standard, repeatable procedure for cutting **beta** and **stable** releases of `Stacked` on `stackShamim/smooth`, modeled after upstream `fursonek/smooth` (`v0.7.1`) and adapted for our side-by-side identity (`stacked.exe` + `stackedctl.exe`).

---

## 1. Versioning Scheme

| Channel | Tag format | `Cargo.toml` `version` | GitHub `--prerelease` | Self-updater (`release.rs`) |
|---|---|---|---|---|
| **Beta / Pre-release** | `vX.Y.Z-beta.N` (e.g. `v0.8.0-beta.1` or `v0.7.2-beta.1`) | `X.Y.Z` *(or `X.Y.Z-beta.N` — see note)* | **`true`** | Ignored by stable users (`prerelease: true` + non-`X.Y.Z` tag) |
| **Stable** | `vX.Y.Z` (e.g. `v0.8.0`) | `X.Y.Z` | `false` | Offered automatically to users via `/releases/latest` |

> **Important `release.rs` note:** `Version::parse()` in `crates/core/src/release.rs` accepts strict `X.Y.Z` numeric versions only. If `Cargo.toml` contains a `-beta.N` suffix, `Version::own()` falls back to `0.0.0`. For beta tags, either:
> - Keep `Cargo.toml` at `X.Y.Z` (matching the target stable version) and tag `vX.Y.Z-beta.N`, **or**
> - Update `Version::parse()` if you want in-app beta version display.

---

## 2. Standard Release Assets

Modeled on upstream `fursonek/smooth@v0.7.1` (`smooth.exe`, `smooth-arm64.exe`, `SHA256SUMS.txt`):

| Asset | Purpose | Notes |
|---|---|---|
| `stacked.exe` | Main Windows x64 shell (`target/release/stacked.exe`) | Stripped fat-LTO binary (~4.5 MB), no `vcruntime140` dependency |
| `stackedctl.exe` | Companion CLI (`target/release/stackedctl.exe`) | Optional script/AI automation CLI (~0.3 MB) |
| `stacked-arm64.exe` | Windows ARM64 shell *(CI only, `continue-on-error: true`)* | Built on `windows-11-arm` runner |
| `SHA256SUMS.txt` | Integrity checksums for every uploaded `.exe` | Verified via `sha256sum --check --strict SHA256SUMS.txt` |
| **Release notes** | Extracted from `CHANGELOG.md` under `## <version>` | Plain user-facing markdown (highlights, new features, fixes, known issues) |

*(Optional for CI releases: GitHub build provenance attestation via `actions/attest@v4`.)*

---

## 3. Pre-Release Checklist (Mandatory Gates)

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets` (**0 warnings**)
3. `cargo test --workspace -- --skip what_this_process_does_is_seen` (**0 failures**)
4. `cargo build --release --locked`
5. Verify no `vcruntime140` dependency in `target/release/stacked.exe`
6. Verify binary identity: `target/release/stacked.exe --version` prints `Stacked <version>`
7. Verify clean `git status` (no unintended edits or untracked local scratch files)
8. Confirm `CHANGELOG.md` has a clear section for the release version
9. Confirm `docs/FEATURE_LEDGER.md` is up to date with verified screenshots

---

## 4. Publishing a Release

### Option A — Manual Local Release via `gh` CLI (fastest for beta builds)

```powershell
# 1. Generate SHA-256 checksums
$dir = "target/release"
$sums = @(
  "$((Get-FileHash "$dir/stacked.exe" -Algorithm SHA256).Hash.ToLower())  stacked.exe"
  "$((Get-FileHash "$dir/stackedctl.exe" -Algorithm SHA256).Hash.ToLower())  stackedctl.exe"
)
$sums | Set-Content -Path "$dir/SHA256SUMS.txt" -Encoding ascii

# 2. Push branch + create tag on `fork` (never `origin`!)
git push fork wave0/stacked-0.7.1
git tag -a vX.Y.Z-beta.1 -m "Stacked vX.Y.Z-beta.1"
git push fork vX.Y.Z-beta.1

# 3. Create GitHub Pre-release with assets & notes
gh release create vX.Y.Z-beta.1 `
  "$dir/stacked.exe" "$dir/stackedctl.exe" "$dir/SHA256SUMS.txt" `
  -R stackShamim/smooth `
  --title "Stacked vX.Y.Z-beta.1" `
  --notes-file scratch/release_notes.md `
  --prerelease
```

### Option B — Automated GitHub Actions (`.github/workflows/release.yml`)

Before using tag-triggered CI releases on `stackShamim/smooth`, update `.github/workflows/release.yml`:
1. Rename `smooth.exe` → `stacked.exe` and `smooth-arm64.exe` → `stacked-arm64.exe`.
2. Add `stackedctl.exe` to build/upload/checksum steps.
3. Update `--version` check from `"Smooth ..."` to `"Stacked ..."`.
4. Add `--prerelease` automatically when `TAG` contains `-` (e.g., `-beta`, `-rc`).
5. Keep Discord announcement step optional/conditional on secret presence.
6. Update `scoop/stacked.json` (if present) on stable releases only — never point stable Scoop manifest at a beta pre-release.

---

## 5. Never Do This

- **Never** push tags or releases to `origin` (`fursonek/smooth`). Always target `fork` (`stackShamim/smooth`).
- **Never** publish a beta release without `--prerelease`.
- **Never** overwrite upstream `smooth.exe` references or rename `Shell_TrayWnd`.

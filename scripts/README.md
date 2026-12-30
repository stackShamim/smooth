# Fork Analysis Script

Standalone tool to scan all forks of `fursonek/smooth` (or any GitHub repo), compare them against upstream, discover all unique screenshots, format readable bulleted features, and generate both:

- **Markdown report:** `docs/forks_report_<YYYY-MM-DD_HHMM>.md` (inline screenshots + bulleted features)
- **Standalone interactive HTML report:** `docs/forks_report_<YYYY-MM-DD_HHMM>.html` (search, theme filters, sort, screenshot galleries, click-to-zoom lightbox, excluded-forks appendix)

## Requirements

- Python 3.9+ (stdlib only — no `pip install` needed)
- Authenticated GitHub CLI (`gh auth status`)

## Usage

```powershell
# Full run (uses incremental cache in .cache/forks_analyzer)
python scripts/analyze_forks.py

# Full run with locally downloaded screenshots (renders in IDE previews & offline)
python scripts/analyze_forks.py --download-images

# Fast test run on the 30 most recently pushed forks
python scripts/analyze_forks.py --max-compare 30

# Skip README/release screenshot crawling or HTML output
python scripts/analyze_forks.py --skip-images
python scripts/analyze_forks.py --no-html

# Force a fresh uncached scan
python scripts/analyze_forks.py --no-cache
```

## How Screenshot Discovery Works

For each feature-bearing fork, `analyze_forks.py` collects **all unique screenshots** from:
1. Newly added/modified image files in the compare diff under `docs/`, `images/`, or `*screenshot*`.
2. Fork's `README.md` (relative paths resolved to `raw.githubusercontent.com/<fork>/<branch>/...`).
3. Latest GitHub Release body markdown/HTML images.

It automatically filters out:
- Stock upstream images inherited from `fursonek/smooth`'s `docs/images/*`.
- Badges, shields, Discord banners, and tiny in-crate app icons (`crates/*/assets/`, `crates/*/res/`, `crates/compose/src/live/`).

## Efficiency

1. **Pre-filtering:** Skips untouched forks where `pushed_at <= created_at`.
2. **Incremental caching:** Caches compare, release, and README-image results in `.cache/forks_analyzer/`.
3. **Parallel worker pool:** Runs `gh api` calls concurrently (`--workers 10`) with retry/backoff and a `--rate-floor` guard (default `100`).
4. **Snapshot reuse:** Writes `forks_snapshot_<timestamp>.json` alongside the cache.

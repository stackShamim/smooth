#!/usr/bin/env python3
"""Standalone, incremental GitHub fork analyzer and MD + HTML report generator.

Zero third-party dependencies (Python 3.9+ stdlib + authenticated `gh` CLI).

Pipeline:
  1. Fetch upstream repo metadata, latest commit, and stock `docs/images/*` names.
  2. Paginate all forks and pre-filter to candidates (`pushed_at > created_at`).
  3. Compare candidates against upstream `<default_branch>` in parallel, reusing
     cached results whenever `(upstream_sha, full_name, branch, pushed_at)` matches.
  4. Fetch latest GitHub Releases + ALL unique screenshots (compare diff, README,
     release body — excluding stock upstream images, badges, and tiny icons) for
     notable ahead forks, cached by `(full_name, pushed_at)`.
  5. Classify forks into feature-bearing themes vs. excluded appendix buckets.
  6. Generate:
     - Timestamped Markdown report (`docs/forks_report_<timestamp>.md`) with
       bulleted feature lists and inline screenshots.
     - Standalone interactive HTML report (`docs/forks_report_<timestamp>.html`)
       with search, theme filters, sort, screenshot galleries, and lightbox.
     - JSON snapshot in `.cache/forks_analyzer/forks_snapshot_<timestamp>.json`.
"""

from __future__ import annotations

import argparse
import base64
import concurrent.futures
import datetime as dt
import html
import json
import re
import subprocess
import sys
import threading
import time
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any
from urllib.parse import quote, urlparse


# ---------------------------------------------------------------------------
# GitHub CLI helpers
# ---------------------------------------------------------------------------

def gh_api(endpoint: str, *, paginate: bool = False, retries: int = 2) -> tuple[Any | None, str | None]:
    cmd = ["gh", "api"]
    if paginate:
        cmd.extend(["--paginate", "--slurp"])
    cmd.append(endpoint)

    last_err = None
    for attempt in range(retries + 1):
        res = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        if res.returncode == 0:
            try:
                data = json.loads(res.stdout)
                if paginate and isinstance(data, list) and data and isinstance(data[0], list):
                    flat: list[Any] = []
                    for page in data:
                        flat.extend(page)
                    return flat, None
                return data, None
            except json.JSONDecodeError as exc:
                return None, f"json decode error: {exc}"
        last_err = res.stderr.strip().splitlines()[0][:240] if res.stderr.strip() else f"exit {res.returncode}"
        if "rate limit" in last_err.lower() or "403" in last_err:
            return None, last_err
        if attempt < retries:
            time.sleep(0.8 * (attempt + 1))
    return None, last_err


def get_rate_limit() -> dict[str, int]:
    data, err = gh_api("rate_limit")
    if err or not isinstance(data, dict):
        return {"remaining": -1, "limit": -1, "reset": 0}
    core = data.get("resources", {}).get("core", {})
    return {
        "remaining": int(core.get("remaining", -1)),
        "limit": int(core.get("limit", -1)),
        "reset": int(core.get("reset", 0)),
    }


# ---------------------------------------------------------------------------
# Classification & bullet helpers
# ---------------------------------------------------------------------------

THEME_RULES: list[tuple[str, re.Pattern[str]]] = [
    ("Cross-Platform Ports", re.compile(
        r"\b(linux|wayland|x11|xwayland|nixos|fedora|kde|plasma|macos|appkit|swift|"
        r"windows 10|win10|without explorer|--shell)\b", re.I)),
    ("Glass, Themes & Visual", re.compile(
        r"\b(liquid glass|edge[- ]bend|refract|shader|lens|bento|skin|luxury|"
        r"explorerblurmica|ascii|aurora|vivid glass|glass tint|transparent|blur|shadow)\b", re.I)),
    ("AI, CLI & Developer Tools", re.compile(
        r"\b(claude|gemini|openai|chatgpt|codex|grok|antigravity|opencode|mistral|"
        r"magpie|t3 code|t4 code|smoothctl|ai limit|ai model|agent|mcp|docker|winget|"
        r"rhai|vs ?code|zed|github contrib|github activity)\b", re.I)),
    ("Capture, Audio & Media", re.compile(
        r"\b(record|mp4|screenshot|annotation|capture editor|visualizer|lyrics|"
        r"lrclib|spotify|netease|aimp|qbittorrent|browser extension|audio|beat|music|"
        r"phone link|movie poster|pixelperch|dual output)\b", re.I)),
    ("Productivity, Calendar & Email", re.compile(
        r"\b(gmail|oauth|totp|obsidian|quick note|google calendar|google tasks|"
        r"outlook|study planner|lock in|alarm|reminder|shut ?down timer|mermaid|"
        r"markdown|scientific calculator|currency|gold rate|lan file|file shar)\b", re.I)),
    ("Windowing, Shell & File Explorer", re.compile(
        r"\b(file explorer|smooth files|rustyfiles|arke|task manager|mission control|"
        r"split[- ]screen|snap|tiling|fisheye|magnif|minimize|bouncing|spotlight|"
        r"search panel|recycle bin|desktop widget|desktop menu|start folder|countdown ring)\b", re.I)),
    ("Hardware, Devices & Telemetry", re.compile(
        r"\b(nitrosense|acer nitro|logitech|galaxy buds|batteryhub|controller|"
        r"per-core|per-thread|thermal|fps|frame counter|cpu temp|gpu temp|gpu monitor|"
        r"vram|speech-to-text|stt|microphone|steam download|meteoalarm)\b", re.I)),
    ("Security & Hardening", re.compile(
        r"\b(authenticode|signed manifest|encrypt|security audit|privacy-first|hardened|ipc)\b", re.I)),
]

LOCALIZATION_RE = re.compile(
    r"\b(i18n|localiz|translat|russian|chinese|simplified chinese|traditional chinese|"
    r"japanese|korean|turkish|portuguese|italian|french|spanish|thai|khmer|ukrainian|"
    r"vietnamese|deutsch|german|polish|zh-cn|zh_cn|ru\.md|locale|language pack)\b|"
    r"(中文|汉化|俄语|русск|локализ|перевод|日本語|한국어)",
    re.I,
)
CI_ONLY_RE = re.compile(
    r"\b(workflow|github actions|ci\b|build\.yml|release\.yml|arm64\.yml|"
    r"manual dispatch|workflow_dispatch|trigger ci|build trigger|noupdates|"
    r"disable automatic update|update readme|merge pull request)\b",
    re.I,
)
BUGFIX_ONLY_RE = re.compile(
    r"^(fix|hotfix|chore|style|test|docs|ci|refactor)(\([^)]*\))?:",
    re.I,
)
MINOR_TWEAK_RE = re.compile(
    r"\b(icon size|tint lower bound|shadow strength|edge gap|npm search|align|"
    r"breathing room|without rotation|hover lift|color\.rs|update readme)\b",
    re.I,
)
NOISE_COMMIT_RE = re.compile(
    r"^(merge |trigger ci|run ci|retry |start ci|format$|rustfmt$|allow clippy|"
    r"satisfy the linter|update readme|bump version|probe token|chore:\s*trigger|"
    r"ci:\s*enable|create .*\.yml|update .*\.yml|add files via upload$)",
    re.I,
)

IMG_EXTS = (".png", ".jpg", ".jpeg", ".webp", ".gif", ".avif")
IMG_MARKDOWN_RE = re.compile(r'!\[[^\]]*\]\(([^)\s]+)|<img[^>]+src=["\']([^"\']+)["\']', re.I)
BADGE_HOST_SUBSTRS = (
    "discord", "badge", "shields.io", "star-history", "codecov", "img.shields",
    "opencollective", "buymeacoffee", "ko-fi", "sponsor",
)
NON_SCREENSHOT_PATH_RE = re.compile(
    r"(^|/)(crates/[^/]+/(assets|res)/|crates/compose/src/live/|film/|icons?/|"
    r"logo\.(png|svg|ico)$|favicon|appicon)",
    re.I,
)


def summarize_crates(files: list[dict[str, Any]]) -> dict[str, int]:
    counts: Counter[str] = Counter()
    for f in files:
        fn = f.get("filename") or ""
        parts = fn.split("/")
        if parts[0] == "crates" and len(parts) >= 2:
            counts[f"crates/{parts[1]}"] += 1
        elif parts[0]:
            counts[parts[0]] += 1
    return dict(counts.most_common(6))


def extract_feature_bullets(commits: list[dict[str, Any]], max_items: int = 12) -> list[dict[str, str]]:
    """Return clean, deduplicated, readable feature bullets from commit history."""
    bullets: list[dict[str, str]] = []
    seen: set[str] = set()
    for c in commits:
        msg = " ".join((c.get("msg") or "").split()).strip()
        if not msg or NOISE_COMMIT_RE.search(msg):
            continue
        norm = re.sub(r"[^a-z0-9\u0080-\uffff]+", " ", msg.lower()).strip()
        if not norm or norm in seen:
            continue
        seen.add(norm)
        bullets.append({
            "sha": (c.get("sha") or "")[:7],
            "date": (c.get("date") or "")[:10],
            "text": msg,
        })
        if len(bullets) >= max_items:
            break
    if not bullets and commits:
        for c in commits[:3]:
            bullets.append({
                "sha": (c.get("sha") or "")[:7],
                "date": (c.get("date") or "")[:10],
                "text": " ".join((c.get("msg") or "").split()).strip(),
            })
    return bullets


def classify_fork(fork: dict[str, Any]) -> tuple[str, str]:
    if fork.get("error"):
        return "excluded", f"Error / {fork['error']}"

    commits = fork.get("commits") or []
    non_merge = [c for c in commits if not (c.get("msg") or "").lower().startswith("merge ")]
    sample_commits = non_merge or commits
    text_blob = " | ".join([
        fork.get("full_name") or "",
        fork.get("description") or "",
        *(c.get("msg") or "" for c in sample_commits[:15]),
    ])
    files = fork.get("files") or []
    only_non_code = bool(files) and all(
        (f.get("filename") or "").startswith((".github/", "docs/"))
        or (f.get("filename") or "").endswith((".md", ".txt", ".yml", ".yaml"))
        for f in files
    )

    if only_non_code:
        return "excluded", "CI / Docs / Workflow-only"

    matched_themes = [name for name, pat in THEME_RULES if pat.search(text_blob)]
    if matched_themes:
        return "feature", matched_themes[0]

    if sample_commits and all(BUGFIX_ONLY_RE.match((c.get("msg") or "").strip()) for c in sample_commits):
        return "excluded", "Bugfix / Maintenance-only"

    if LOCALIZATION_RE.search(text_blob) and fork.get("ahead_by", 0) <= 20:
        return "excluded", "Localization-only"

    if CI_ONLY_RE.search(text_blob) and fork.get("ahead_by", 0) <= 5:
        return "excluded", "CI / Update-config-only"

    if MINOR_TWEAK_RE.search(text_blob) and fork.get("ahead_by", 0) <= 5:
        return "excluded", "Minor UI tweak"

    if fork.get("ahead_by", 0) >= 8 or fork.get("stars", 0) > 0:
        return "feature", "Other / Multi-Feature"

    if fork.get("ahead_by", 0) == 1 and len(files) <= 3:
        return "excluded", "Tiny single-commit tweak"

    return "feature", "Other / Targeted Feature"


# ---------------------------------------------------------------------------
# Screenshot discovery (compare diff + README + release body)
# ---------------------------------------------------------------------------

def is_valid_image_url(url: str, stock_names: set[str], upstream_repo: str) -> bool:
    u = (url or "").strip()
    if not u or u.startswith("data:") or u.startswith("#"):
        return False
    low = u.lower()
    if any(bad in low for bad in BADGE_HOST_SUBSTRS):
        return False
    parsed = urlparse(u)
    path_low = parsed.path.lower()
    if not path_low.endswith(IMG_EXTS):
        # Allow GitHub user-attachments / private-user-images without file extension
        if "user-attachments/assets" not in low and "user-images.githubusercontent.com" not in low:
            return False
    if upstream_repo.lower() in low and "raw.githubusercontent.com" in low:
        return False
    if NON_SCREENSHOT_PATH_RE.search(parsed.path):
        return False
    filename = Path(parsed.path).name.lower()
    if filename in stock_names:
        return False
    return True


def normalize_image_url(raw: str, full_name: str, branch: str) -> str:
    u = raw.strip().strip("<>")
    if u.startswith(("http://", "https://")):
        return u
    clean = u.lstrip("./").lstrip("/")
    return f"https://raw.githubusercontent.com/{full_name}/{quote(branch)}/{quote(clean, safe='/')}"


def extract_images_from_markdown(md_text: str, full_name: str, branch: str, stock_names: set[str], upstream_repo: str) -> list[str]:
    found: list[str] = []
    for m in IMG_MARKDOWN_RE.findall(md_text or ""):
        raw = m[0] or m[1]
        if not raw:
            continue
        url = normalize_image_url(raw, full_name, branch)
        if is_valid_image_url(url, stock_names, upstream_repo):
            found.append(url)
    return found


def fetch_upstream_stock_images(repo: str, branch: str) -> set[str]:
    names: set[str] = {"discord.webp", "discord.png", "banner.webp", "banner.png", "banner.avif"}
    data, err = gh_api(f"repos/{repo}/contents/docs/images?ref={quote(branch)}")
    if not err and isinstance(data, list):
        for item in data:
            n = (item.get("name") or "").lower()
            if n:
                names.add(n)
    return names


def collect_diff_images(fork: dict[str, Any], stock_names: set[str], upstream_repo: str) -> list[str]:
    full_name = fork["full_name"]
    branch = fork.get("branch") or "main"
    imgs: list[str] = []
    for f in fork.get("files") or []:
        fn = f.get("filename") or ""
        if f.get("status") == "removed":
            continue
        fn_low = fn.lower()
        if not fn_low.endswith(IMG_EXTS):
            continue
        if NON_SCREENSHOT_PATH_RE.search(fn):
            continue
        if not (fn_low.startswith("docs/") or "screenshot" in fn_low or fn_low.startswith("images/")):
            continue
        url = normalize_image_url(fn, full_name, branch)
        if is_valid_image_url(url, stock_names, upstream_repo):
            imgs.append(url)
    return imgs


def embed_inline_thumbnails(forks: list[dict[str, Any]], report_dir: Path, max_w: int = 520, quality: int = 68) -> int:
    """Attach crisp inline WebP data-URI thumbnails so HTML works inside sandboxed previews."""
    try:
        from PIL import Image
    except ImportError:
        print("[thumbs] Pillow not installed; skipping inline WebP thumbnails.", flush=True)
        return 0
    import io

    embedded = 0
    for f in forks:
        shots = f.get("screenshots") or []
        if not shots:
            continue
        thumbs: list[str] = []
        for rel in shots:
            p = Path(rel) if Path(rel).is_absolute() else (report_dir / rel)
            if not p.exists():
                thumbs.append(rel)
                continue
            try:
                with Image.open(p) as im:
                    im.seek(0)
                    if im.mode in ("RGBA", "LA", "P"):
                        im = im.convert("RGBA")
                        bg = Image.new("RGB", im.size, (16, 20, 30))
                        bg.paste(im, mask=im.split()[-1])
                        im = bg
                    else:
                        im = im.convert("RGB")
                    if im.width > max_w:
                        h = max(1, int(im.height * (max_w / im.width)))
                        im = im.resize((max_w, h), Image.Resampling.LANCZOS)
                    buf = io.BytesIO()
                    im.save(buf, format="WEBP", quality=quality, method=4)
                    thumbs.append("data:image/webp;base64," + base64.b64encode(buf.getvalue()).decode("ascii"))
                    embedded += 1
            except Exception:
                thumbs.append(rel)
        f["thumbs"] = thumbs
    print(f"[thumbs] embedded {embedded} inline WebP data URIs.", flush=True)
    return embedded


def dedupe_urls(urls: list[str]) -> list[str]:
    seen: set[str] = set()
    out: list[str] = []
    for u in urls:
        key = u.split("?")[0].lower()
        if key not in seen:
            seen.add(key)
            out.append(u)
    return out


def download_screenshots(
    forks: list[dict[str, Any]],
    assets_root: Path,
    report_dir: Path,
    *,
    workers: int = 12,
) -> tuple[int, int, int]:
    """Download unique screenshots locally and rewrite fork['screenshots'] to relative paths.

    Returns (downloaded_now, reused_cached, failed).
    """
    import hashlib
    import urllib.request

    tasks: list[tuple[dict[str, Any], int, str, Path]] = []
    for f in forks:
        shots = f.get("screenshots") or []
        if not shots:
            continue
        safe_repo = f["full_name"].replace("/", "__")
        repo_dir = assets_root / safe_repo
        for idx, url in enumerate(shots):
            parsed = urlparse(url)
            name = Path(parsed.path).name or f"shot_{idx}.png"
            name = re.sub(r"[^A-Za-z0-9._-]+", "_", name)
            h = hashlib.sha1(url.encode("utf-8")).hexdigest()[:6]
            dest = repo_dir / f"{idx + 1:02d}_{h}_{name}"
            tasks.append((f, idx, url, dest))

    if not tasks:
        return 0, 0, 0

    def fetch_one(item: tuple[dict[str, Any], int, str, Path]) -> tuple[dict[str, Any], int, str, str]:
        f, idx, url, dest = item
        if dest.exists() and dest.stat().st_size > 0:
            rel = dest.relative_to(report_dir).as_posix() if dest.is_relative_to(report_dir) else dest.as_posix()
            return f, idx, rel, "cached"
        try:
            dest.parent.mkdir(parents=True, exist_ok=True)
            req = urllib.request.Request(url, headers={"User-Agent": "smooth-fork-analyzer/1.0"})
            with urllib.request.urlopen(req, timeout=20) as resp:
                if resp.status != 200:
                    return f, idx, url, "failed"
                dest.write_bytes(resp.read())
            rel = dest.relative_to(report_dir).as_posix() if dest.is_relative_to(report_dir) else dest.as_posix()
            return f, idx, rel, "downloaded"
        except Exception:
            return f, idx, url, "failed"

    downloaded = reused = failed = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, workers)) as ex:
        for i, (f, idx, new_ref, status) in enumerate(ex.map(fetch_one, tasks), 1):
            f["screenshots"][idx] = new_ref
            if status == "downloaded":
                downloaded += 1
            elif status == "cached":
                reused += 1
            else:
                failed += 1
            if i % 50 == 0 or i == len(tasks):
                print(f"[download] {i}/{len(tasks)} | new={downloaded} cached={reused} failed={failed}", flush=True)
    return downloaded, reused, failed


# ---------------------------------------------------------------------------
# Markdown report renderer
# ---------------------------------------------------------------------------

def fmt_cell(text: str, limit: int = 120) -> str:
    clean = " ".join((text or "").replace("|", "\\|").split())
    return clean if len(clean) <= limit else clean[: limit - 1].rstrip() + "…"


def render_markdown(
    *,
    repo: str,
    upstream_meta: dict[str, Any],
    upstream_head: str,
    upstream_version: str | None,
    stats: dict[str, int],
    ahead_forks: list[dict[str, Any]],
    excluded_forks: list[dict[str, Any]],
    generated_at: dt.datetime,
    html_name: str | None,
) -> str:
    feature_forks = [f for f in ahead_forks if f.get("_kind") == "feature"]
    feature_forks.sort(key=lambda f: (-f.get("stars", 0), -f.get("ahead_by", 0), f.get("behind_by", 99999)))

    by_theme: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for f in feature_forks:
        by_theme[f.get("_label", "Other / Multi-Feature")].append(f)

    by_excl: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for f in excluded_forks:
        by_excl[f.get("_label", "Other")].append(f)

    total_shots = sum(len(f.get("screenshots") or []) for f in feature_forks)
    forks_with_shots = sum(1 for f in feature_forks if f.get("screenshots"))
    ver_str = f"`{upstream_version}` " if upstream_version else ""

    lines: list[str] = [
        f"# Forks Report: `{repo}`",
        "",
        f"**Generated:** {generated_at.strftime('%Y-%m-%d %H:%M (%z)')}  ",
        f"**Upstream:** [{repo}](https://github.com/{repo}) — `{upstream_meta['default_branch']}` "
        f"{ver_str}(`{upstream_head[:7]}`, pushed `{(upstream_meta.get('pushed_at') or '')[:10]}`), "
        f"**{upstream_meta.get('stargazers_count', 0):,} stars**, "
        f"**{upstream_meta.get('forks_count', 0):,} forks**",
    ]
    if html_name:
        lines.append(f"**Interactive HTML Report:** [{html_name}]({html_name})")

    lines.extend([
        "",
        "## 1. Scan Summary",
        "",
        f"- **Total forks fetched:** {stats['total_fetched']}",
        f"- **Active candidates (`pushed_at > created_at`):** {stats['candidates']}",
        f"- **Cache hits (skipped compare API):** {stats['cache_hits']}",
        f"- **Ahead of upstream (`ahead_by > 0`):** {stats['ahead_count']}",
        f"- **Classified as feature-bearing:** {len(feature_forks)}",
        f"- **Classified as excluded (appendix):** {len(excluded_forks)}",
        f"- **Forks with GitHub Releases:** {stats['releases_found']}",
        f"- **Forks with unique screenshots:** {forks_with_shots} (**{total_shots}** total unique images)",
        "",
        "| Bucket | Count |",
        "|---|---:|",
        f"| 10+ commits ahead | {sum(1 for f in ahead_forks if f.get('ahead_by', 0) >= 10)} |",
        f"| 2–9 commits ahead | {sum(1 for f in ahead_forks if 2 <= f.get('ahead_by', 0) <= 9)} |",
        f"| 1 commit ahead | {sum(1 for f in ahead_forks if f.get('ahead_by', 0) == 1)} |",
        f"| Forks with `stars > 0` | {sum(1 for f in ahead_forks if f.get('stars', 0) > 0)} |",
        "",
        "## 2. Feature-Bearing Forks Summary",
        "",
        "| Fork | Stars | Ahead / Behind | Release | Shots | Pushed | Theme | Top Feature |",
        "|---|---:|---:|---|---:|---|---|---|",
    ])

    for f in feature_forks:
        name = f["full_name"]
        rel = f.get("release")
        rel_str = f"`{rel['tag']}`" if rel else "—"
        shots_cnt = len(f.get("screenshots") or [])
        bullets = f.get("feature_bullets") or []
        top_feat = bullets[0]["text"] if bullets else (f.get("description") or "")
        lines.append(
            f"| [{name}](https://github.com/{name}) | {f.get('stars', 0)} | "
            f"{f.get('ahead_by', 0)} / {f.get('behind_by', 0)} | {rel_str} | {shots_cnt} | "
            f"{(f.get('pushed_at') or '')[:10]} | {f.get('_label', '')} | {fmt_cell(top_feat, 90)} |"
        )

    lines.extend(["", "## 3. Deep Review by Theme (Bulleted Features & Screenshots)", ""])
    theme_order = [name for name, _ in THEME_RULES] + ["Other / Multi-Feature", "Other / Targeted Feature"]
    for theme in theme_order:
        group = by_theme.get(theme)
        if not group:
            continue
        lines.extend([f"### {theme} ({len(group)})", ""])
        for f in group:
            name = f["full_name"]
            rel = f.get("release")
            rel_str = f"`{rel['tag']}` ({rel['published_at']})" if rel else "none"
            crates = ", ".join(f"`{k}`:{v}" for k, v in (f.get("crates") or {}).items()) or "—"
            lines.append(
                f"#### [{name}](https://github.com/{name}) "
                f"({f.get('stars', 0)}★ · {f.get('ahead_by', 0)} ahead / {f.get('behind_by', 0)} behind · "
                f"release: {rel_str} · pushed: {(f.get('pushed_at') or '')[:10]})"
            )
            lines.append("")
            if f.get("description"):
                lines.append(f"> {fmt_cell(f['description'], 200)}")
                lines.append("")
            lines.append(f"**Files touched:** {f.get('files_count', 0)} ({crates})")
            lines.append("")
            bullets = f.get("feature_bullets") or []
            if bullets:
                lines.append("**Features & Changes:**")
                for b in bullets:
                    lines.append(f"- `{b['sha']}` ({b['date']}) {b['text']}")
                lines.append("")
            shots = f.get("screenshots") or []
            if shots:
                lines.append(f"**Screenshots ({len(shots)}):**")
                lines.append("")
                for i, url in enumerate(shots, 1):
                    alt = f"{name} screenshot {i}"
                    lines.append(f"![{alt}]({url})")
                lines.append("")
            lines.append("---")
            lines.append("")

    lines.extend([
        "## 4. Appendix: Excluded Forks",
        "",
        "| Category | Count | Sample Forks |",
        "|---|---:|---|",
    ])
    for label, group in sorted(by_excl.items(), key=lambda kv: -len(kv[1])):
        sample = ", ".join(f"`{f['full_name']}`" for f in group[:15])
        if len(group) > 15:
            sample += f", … (+{len(group) - 15} more)"
        lines.append(f"| {label} | {len(group)} | {sample} |")
    lines.append("")
    return "\n".join(lines)


# ---------------------------------------------------------------------------
# Standalone HTML report renderer
# ---------------------------------------------------------------------------

def render_html(
    *,
    repo: str,
    upstream_meta: dict[str, Any],
    upstream_head: str,
    upstream_version: str | None,
    stats: dict[str, int],
    ahead_forks: list[dict[str, Any]],
    excluded_forks: list[dict[str, Any]],
    generated_at: dt.datetime,
) -> str:
    feature_forks = [f for f in ahead_forks if f.get("_kind") == "feature"]
    feature_forks.sort(key=lambda f: (-f.get("stars", 0), -f.get("ahead_by", 0), f.get("behind_by", 99999)))

    by_excl: dict[str, list[str]] = defaultdict(list)
    for f in excluded_forks:
        by_excl[f.get("_label", "Other")].append(f["full_name"])

    payload = {
        "repo": repo,
        "branch": upstream_meta["default_branch"],
        "upstream_head": upstream_head[:7],
        "upstream_version": upstream_version or "",
        "upstream_pushed": (upstream_meta.get("pushed_at") or "")[:10],
        "upstream_stars": upstream_meta.get("stargazers_count", 0),
        "upstream_forks": upstream_meta.get("forks_count", 0),
        "generated_at": generated_at.strftime("%Y-%m-%d %H:%M %Z"),
        "stats": {
            **stats,
            "feature_count": len(feature_forks),
            "excluded_count": len(excluded_forks),
            "forks_with_screenshots": sum(1 for f in feature_forks if f.get("screenshots")),
            "total_screenshots": sum(len(f.get("screenshots") or []) for f in feature_forks),
        },
        "forks": [
            {
                "name": f["full_name"],
                "url": f"https://github.com/{f['full_name']}",
                "stars": f.get("stars", 0),
                "ahead": f.get("ahead_by", 0),
                "behind": f.get("behind_by", 0),
                "pushed": (f.get("pushed_at") or "")[:10],
                "desc": f.get("description") or "",
                "theme": f.get("_label") or "Other",
                "files_count": f.get("files_count", 0),
                "crates": f.get("crates") or {},
                "release": f.get("release"),
                "bullets": f.get("feature_bullets") or [],
                "screenshots": f.get("screenshots") or [],
                "thumbs": f.get("thumbs") or [],
            }
            for f in feature_forks
        ],
        "excluded": [
            {"label": label, "count": len(names), "forks": names}
            for label, names in sorted(by_excl.items(), key=lambda kv: -len(kv[1]))
        ],
    }

    json_blob = json.dumps(payload, ensure_ascii=False).replace("</", "<\\/")
    title = html.escape(f"Forks Report · {repo} ({generated_at.strftime('%Y-%m-%d')})")

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title}</title>
<style>
  :root {{
    --bg: #0b0e14;
    --surface: rgba(20, 25, 36, 0.78);
    --surface-2: rgba(29, 36, 52, 0.85);
    --border: rgba(255, 255, 255, 0.09);
    --border-hi: rgba(125, 180, 255, 0.35);
    --text: #e9eef7;
    --muted: #9aa7bd;
    --accent: #6aa9ff;
    --accent-2: #5eead4;
    --amber: #fbbf24;
    --green: #4ade80;
    --radius: 14px;
    --shadow: 0 12px 32px rgba(0, 0, 0, 0.38);
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    font-family: Inter, "Segoe UI", system-ui, -apple-system, sans-serif;
    background:
      radial-gradient(1200px 600px at 10% -10%, rgba(106,169,255,0.16), transparent 60%),
      radial-gradient(900px 500px at 95% 0%, rgba(94,234,212,0.11), transparent 55%),
      var(--bg);
    color: var(--text);
    line-height: 1.5;
  }}
  a {{ color: var(--accent); text-decoration: none; }}
  a:hover {{ text-decoration: underline; }}
  .wrap {{ max-width: 1320px; margin: 0 auto; padding: 28px 20px 64px; }}
  header {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 20px;
    padding: 24px 28px;
    backdrop-filter: blur(18px);
    box-shadow: var(--shadow);
  }}
  header h1 {{ margin: 0 0 6px; font-size: 26px; letter-spacing: -0.02em; }}
  header .sub {{ color: var(--muted); font-size: 14px; }}
  .kpis {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
    margin-top: 18px;
  }}
  .kpi {{
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px 14px;
  }}
  .kpi .v {{ font-size: 22px; font-weight: 700; color: #fff; }}
  .kpi .k {{ font-size: 12px; color: var(--muted); }}
  .controls {{
    position: sticky;
    top: 10px;
    z-index: 20;
    margin: 20px 0;
    padding: 14px;
    background: rgba(14, 18, 27, 0.9);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }}
  .controls-row {{ display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }}
  input[type="search"], select {{
    background: var(--surface-2);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 9px 12px;
    font-size: 14px;
    outline: none;
  }}
  input[type="search"] {{ flex: 1; min-width: 240px; }}
  input[type="search"]:focus, select:focus {{ border-color: var(--border-hi); }}
  .toggle {{
    display: inline-flex; align-items: center; gap: 6px;
    font-size: 13px; color: var(--text); cursor: pointer;
    padding: 7px 12px; border-radius: 10px;
    background: var(--surface-2); border: 1px solid var(--border);
  }}
  .pills {{ display: flex; flex-wrap: wrap; gap: 6px; }}
  .pill {{
    padding: 5px 11px; font-size: 12px; border-radius: 999px;
    background: var(--surface-2); border: 1px solid var(--border);
    color: var(--muted); cursor: pointer; transition: 0.15s ease;
  }}
  .pill:hover {{ color: var(--text); border-color: var(--border-hi); }}
  .pill.active {{
    background: rgba(106,169,255,0.2);
    border-color: var(--accent);
    color: #fff;
  }}
  .count-note {{ font-size: 12px; color: var(--muted); margin-left: auto; }}
  .grid {{ display: flex; flex-direction: column; gap: 16px; }}
  .card {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 20px 22px;
    backdrop-filter: blur(14px);
    box-shadow: var(--shadow);
  }}
  .card:hover {{ border-color: rgba(255,255,255,0.16); }}
  .card-head {{
    display: flex; flex-wrap: wrap; gap: 10px; align-items: center;
    justify-content: space-between; margin-bottom: 8px;
  }}
  .fork-title {{ font-size: 18px; font-weight: 700; letter-spacing: -0.01em; }}
  .badges {{ display: flex; flex-wrap: wrap; gap: 6px; }}
  .badge {{
    font-size: 11px; padding: 3px 8px; border-radius: 999px;
    background: var(--surface-2); border: 1px solid var(--border);
    color: var(--muted); white-space: nowrap;
  }}
  .badge.stars {{ color: var(--amber); border-color: rgba(251,191,36,0.35); }}
  .badge.theme {{ color: var(--accent-2); border-color: rgba(94,234,212,0.3); }}
  .badge.rel {{ color: var(--green); border-color: rgba(74,222,128,0.3); }}
  .desc {{ color: var(--muted); font-size: 14px; margin: 6px 0 12px; }}
  .meta-line {{ font-size: 12px; color: var(--muted); margin-bottom: 10px; }}
  .meta-line code {{
    background: rgba(255,255,255,0.06); padding: 1px 5px; border-radius: 5px;
    color: #cbd5e1; font-size: 11px; margin-right: 4px;
  }}
  ul.bullets {{ margin: 0 0 12px; padding-left: 18px; font-size: 13.5px; }}
  ul.bullets li {{ margin-bottom: 4px; }}
  ul.bullets code {{
    font-size: 11px; color: var(--accent);
    background: rgba(106,169,255,0.12); padding: 1px 5px; border-radius: 4px;
    margin-right: 6px;
  }}
  .dt {{ color: var(--muted); font-size: 11px; margin-right: 6px; }}
  .gallery-label {{ font-size: 12px; color: var(--muted); margin: 8px 0 6px; font-weight: 600; }}
  .gallery {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 10px;
  }}
  .gallery img {{
    width: 100%; height: 170px; object-fit: cover;
    border-radius: 10px; border: 1px solid var(--border);
    background: #10141e; cursor: zoom-in;
    transition: transform 0.16s ease, border-color 0.16s ease;
  }}
  .gallery img:hover {{ transform: translateY(-2px); border-color: var(--accent); }}
  .shot-wrap {{ position: relative; }}
  .shot-fallback {{
    display: none; align-items: center; justify-content: center;
    height: 170px; padding: 12px; text-align: center; font-size: 12px;
    border-radius: 10px; border: 1px dashed var(--border-hi);
    background: var(--surface-2); color: var(--accent);
  }}
  .shot-wrap.shot-broken img {{ display: none; }}
  .shot-wrap.shot-broken .shot-fallback {{ display: flex; }}
  details.appendix {{
    margin-top: 28px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 16px 20px;
  }}
  details.appendix summary {{ cursor: pointer; font-weight: 600; font-size: 15px; }}
  table {{ width: 100%; border-collapse: collapse; margin-top: 12px; font-size: 13px; }}
  th, td {{ text-align: left; padding: 8px 10px; border-bottom: 1px solid var(--border); vertical-align: top; }}
  th {{ color: var(--muted); font-weight: 600; }}
  .lightbox {{
    position: fixed; inset: 0; z-index: 100;
    background: rgba(5, 8, 13, 0.92); backdrop-filter: blur(8px);
    display: none; align-items: center; justify-content: center; flex-direction: column;
    padding: 20px;
  }}
  .lightbox.open {{ display: flex; }}
  .lightbox img {{ max-width: 94vw; max-height: 82vh; border-radius: 10px; box-shadow: var(--shadow); }}
  .lb-bar {{
    margin-top: 12px; display: flex; gap: 12px; align-items: center;
    color: var(--muted); font-size: 13px;
  }}
  .lb-btn {{
    background: var(--surface-2); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; padding: 6px 12px; cursor: pointer; font-size: 13px;
  }}
  .lb-btn:hover {{ border-color: var(--accent); }}
  .empty {{ text-align: center; padding: 48px; color: var(--muted); }}
</style>
</head>
<body>
<div class="wrap">
  <header>
    <h1>Forks Report: <a href="https://github.com/{html.escape(repo)}" target="_blank">{html.escape(repo)}</a></h1>
    <div class="sub" id="subtitle"></div>
    <div class="kpis" id="kpis"></div>
  </header>

  <section class="controls">
    <div class="controls-row">
      <input type="search" id="search" placeholder="Search forks, features, commits, crates..." />
      <select id="sort">
        <option value="stars">Sort: Stars</option>
        <option value="ahead">Sort: Commits Ahead</option>
        <option value="shots">Sort: Screenshots</option>
        <option value="pushed">Sort: Recently Pushed</option>
      </select>
      <label class="toggle"><input type="checkbox" id="onlyShots" /> With screenshots only</label>
      <span class="count-note" id="countNote"></span>
    </div>
    <div class="pills" id="themePills"></div>
  </section>

  <main class="grid" id="grid"></main>

  <details class="appendix" id="appendix">
    <summary id="appendixSummary">Excluded Forks Appendix</summary>
    <div id="appendixBody"></div>
  </details>
</div>

<div class="lightbox" id="lightbox">
  <img id="lbImg" alt="Screenshot preview" />
  <div class="lb-bar">
    <button class="lb-btn" id="lbPrev">&#8592; Prev</button>
    <span id="lbCaption"></span>
    <button class="lb-btn" id="lbNext">Next &#8594;</button>
    <a class="lb-btn" id="lbRaw" target="_blank" rel="noopener">Open full</a>
    <button class="lb-btn" id="lbClose">Close (Esc)</button>
  </div>
</div>

<script>
const DATA = {json_blob};

const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({{"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}}[c]));

document.getElementById("subtitle").textContent =
  `Generated ${{DATA.generated_at}} · Upstream ${{DATA.branch}} ${{DATA.upstream_version}} (${{DATA.upstream_head}}, pushed ${{DATA.upstream_pushed}}) · ${{DATA.upstream_stars.toLocaleString()}} stars · ${{DATA.upstream_forks.toLocaleString()}} forks`;

const kpiItems = [
  ["Total Fetched", DATA.stats.total_fetched],
  ["Ahead of Upstream", DATA.stats.ahead_count],
  ["Feature Forks", DATA.stats.feature_count],
  ["Forks w/ Screenshots", DATA.stats.forks_with_screenshots],
  ["Unique Screenshots", DATA.stats.total_screenshots],
  ["With Releases", DATA.stats.releases_found],
  ["Excluded (Appendix)", DATA.stats.excluded_count],
];
document.getElementById("kpis").innerHTML = kpiItems.map(([k,v]) =>
  `<div class="kpi"><div class="v">${{v}}</div><div class="k">${{k}}</div></div>`
).join("");

const themeCounts = {{}};
DATA.forks.forEach(f => {{ themeCounts[f.theme] = (themeCounts[f.theme] || 0) + 1; }});
const themes = ["All", ...Object.keys(themeCounts).sort((a,b) => themeCounts[b] - themeCounts[a])];
let activeTheme = "All";

const pillsEl = document.getElementById("themePills");
function renderPills() {{
  pillsEl.innerHTML = themes.map(t => {{
    const cnt = t === "All" ? DATA.forks.length : themeCounts[t];
    return `<button class="pill ${{t === activeTheme ? "active" : ""}}" data-theme="${{esc(t)}}">${{esc(t)}} (${{cnt}})</button>`;
  }}).join("");
  pillsEl.querySelectorAll(".pill").forEach(btn => {{
    btn.addEventListener("click", () => {{ activeTheme = btn.dataset.theme; renderPills(); renderList(); }});
  }});
}}

let lbList = [];
let lbThumbs = [];
let lbIdx = 0;
let lbFork = "";
const lb = document.getElementById("lightbox");
const lbImg = document.getElementById("lbImg");
const lbCap = document.getElementById("lbCaption");
const lbRaw = document.getElementById("lbRaw");

function showLb(idx) {{
  lbIdx = (idx + lbList.length) % lbList.length;
  const u = lbList[lbIdx];
  const t = (lbThumbs && lbThumbs[lbIdx]) ? lbThumbs[lbIdx] : u;
  lbImg.onerror = () => {{ if (lbImg.src !== t) lbImg.src = t; }};
  lbImg.src = t;
  lbRaw.href = u;
  lbCap.textContent = `${{lbFork}} — ${{lbIdx + 1}} / ${{lbList.length}}`;
  lb.classList.add("open");
}}
document.getElementById("lbPrev").onclick = () => showLb(lbIdx - 1);
document.getElementById("lbNext").onclick = () => showLb(lbIdx + 1);
document.getElementById("lbClose").onclick = () => lb.classList.remove("open");
lb.addEventListener("click", e => {{ if (e.target === lb) lb.classList.remove("open"); }});
document.addEventListener("keydown", e => {{
  if (!lb.classList.contains("open")) return;
  if (e.key === "Escape") lb.classList.remove("open");
  if (e.key === "ArrowLeft") showLb(lbIdx - 1);
  if (e.key === "ArrowRight") showLb(lbIdx + 1);
}});

function renderList() {{
  const q = document.getElementById("search").value.trim().toLowerCase();
  const sort = document.getElementById("sort").value;
  const onlyShots = document.getElementById("onlyShots").checked;

  let items = DATA.forks.filter(f => {{
    if (activeTheme !== "All" && f.theme !== activeTheme) return false;
    if (onlyShots && !f.screenshots.length) return false;
    if (!q) return true;
    const hay = [
      f.name, f.desc, f.theme,
      ...Object.keys(f.crates),
      ...f.bullets.map(b => b.text + " " + b.sha),
      f.release ? f.release.tag : ""
    ].join(" ").toLowerCase();
    return hay.includes(q);
  }});

  items.sort((a,b) => {{
    if (sort === "ahead") return b.ahead - a.ahead || b.stars - a.stars;
    if (sort === "shots") return b.screenshots.length - a.screenshots.length || b.stars - a.stars || b.ahead - a.ahead;
    if (sort === "pushed") return b.pushed.localeCompare(a.pushed) || b.stars - a.stars;
    return b.stars - a.stars || b.ahead - a.ahead || a.behind - b.behind;
  }});

  document.getElementById("countNote").textContent = `Showing ${{items.length}} of ${{DATA.forks.length}} feature forks`;
  const grid = document.getElementById("grid");
  if (!items.length) {{
    grid.innerHTML = `<div class="empty">No forks match your filters.</div>`;
    return;
  }}

  grid.innerHTML = items.map((f, fi) => {{
    const rel = f.release ? `<span class="badge rel">${{esc(f.release.tag)}} (${{esc(f.release.published_at)}})</span>` : "";
    const crates = Object.entries(f.crates).map(([k,v]) => `<code>${{esc(k)}}:${{v}}</code>`).join("");
    const bullets = f.bullets.map(b =>
      `<li><code>${{esc(b.sha)}}</code><span class="dt">${{esc(b.date)}}</span>${{esc(b.text)}}</li>`
    ).join("");
    const gallery = f.screenshots.length
      ? `<div class="gallery-label">Screenshots (${{f.screenshots.length}})</div><div class="gallery">` +
        f.screenshots.map((u, i) => {{ const src = (f.thumbs && f.thumbs[i]) ? f.thumbs[i] : u; return `<div class="shot-wrap"><img loading="lazy" referrerpolicy="no-referrer" src="${{esc(src)}}" data-fi="${{fi}}" data-idx="${{i}}" alt="${{esc(f.name)}} screenshot ${{i+1}}" onerror="this.parentElement.classList.add('shot-broken')" /><a class="shot-fallback" href="${{esc(u)}}" target="_blank" rel="noopener">Open image #${{i+1}}</a></div>`; }}).join("") +
        `</div>`
      : "";
    return `
      <article class="card">
        <div class="card-head">
          <a class="fork-title" href="${{esc(f.url)}}" target="_blank" rel="noopener">${{esc(f.name)}}</a>
          <div class="badges">
            ${{f.stars ? `<span class="badge stars">★ ${{f.stars}}</span>` : ""}}
            <span class="badge">+${{f.ahead}} / -${{f.behind}}</span>
            <span class="badge">pushed ${{esc(f.pushed)}}</span>
            ${{rel}}
            <span class="badge theme">${{esc(f.theme)}}</span>
          </div>
        </div>
        ${{f.desc ? `<div class="desc">${{esc(f.desc)}}</div>` : ""}}
        <div class="meta-line"><strong>${{f.files_count}} files</strong> ${{crates}}</div>
        ${{bullets ? `<ul class="bullets">${{bullets}}</ul>` : ""}}
        ${{gallery}}
      </article>
    `;
  }}).join("");

  grid.querySelectorAll(".gallery img").forEach(img => {{
    img.addEventListener("click", () => {{
      const f = items[Number(img.dataset.fi)];
      lbFork = f.name;
      lbList = f.screenshots;
      lbThumbs = f.thumbs || f.screenshots;
      showLb(Number(img.dataset.idx));
    }});
  }});
}}

document.getElementById("search").addEventListener("input", renderList);
document.getElementById("sort").addEventListener("change", renderList);
document.getElementById("onlyShots").addEventListener("change", renderList);

document.getElementById("appendixSummary").textContent = `Excluded Forks Appendix (${{DATA.stats.excluded_count}})`;
document.getElementById("appendixBody").innerHTML = `<table><thead><tr><th>Category</th><th>Count</th><th>Forks</th></tr></thead><tbody>` +
  DATA.excluded.map(g => `<tr><td>${{esc(g.label)}}</td><td>${{g.count}}</td><td>${{g.forks.map(n => `<code>${{esc(n)}}</code>`).join(", ")}}</td></tr>`).join("") +
  `</tbody></table>`;

renderPills();
renderList();
</script>
</body>
</html>
"""


# ---------------------------------------------------------------------------
# Cache & main pipeline
# ---------------------------------------------------------------------------

def load_cache(cache_file: Path) -> dict[str, Any]:
    if not cache_file.exists():
        return {"upstream_sha": None, "compares": {}, "releases": {}, "readmes": {}}
    try:
        data = json.loads(cache_file.read_text(encoding="utf-8"))
        data.setdefault("compares", {})
        data.setdefault("releases", {})
        data.setdefault("readmes", {})
        return data
    except Exception:
        return {"upstream_sha": None, "compares": {}, "releases": {}, "readmes": {}}


def save_cache(cache_file: Path, cache: dict[str, Any]) -> None:
    cache_file.parent.mkdir(parents=True, exist_ok=True)
    cache_file.write_text(json.dumps(cache, indent=2, ensure_ascii=False), encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description="Analyze GitHub forks and generate Markdown + standalone HTML reports.")
    parser.add_argument("--repo", default="fursonek/smooth", help="Upstream GitHub repo (owner/name).")
    parser.add_argument("--branch", default=None, help="Upstream branch override.")
    parser.add_argument("--out", default=None, help="Output Markdown path (defaults to docs/forks_report_<ts>.md).")
    parser.add_argument("--html-out", default=None, help="Output HTML path (defaults to matching .html path).")
    parser.add_argument("--cache-dir", default=".cache/forks_analyzer", help="Incremental cache & snapshot directory.")
    parser.add_argument("--workers", type=int, default=10, help="Parallel worker threads.")
    parser.add_argument("--min-ahead-release", type=int, default=5, help="Fetch releases for forks >= N commits ahead.")
    parser.add_argument("--max-compare", type=int, default=0, help="Limit candidate compares (0 = unlimited).")
    parser.add_argument("--rate-floor", type=int, default=100, help="Stop early if core API remaining drops below this.")
    parser.add_argument("--skip-releases", action="store_true", help="Skip GitHub Release lookups.")
    parser.add_argument("--skip-images", action="store_true", help="Skip README/release screenshot discovery.")
    parser.add_argument("--download-images", action="store_true", help="Download screenshots locally for offline/IDE preview.")
    parser.add_argument("--assets-dir", default="docs/assets/forks", help="Local folder for downloaded screenshots.")
    parser.add_argument("--no-html", action="store_true", help="Skip generating the standalone HTML report.")
    parser.add_argument("--no-cache", action="store_true", help="Ignore existing cache.")
    args = parser.parse_args()

    rate_before = get_rate_limit()
    print(f"[rate] remaining={rate_before['remaining']}/{rate_before['limit']}", flush=True)

    upstream_meta, err = gh_api(f"repos/{args.repo}")
    if err or not isinstance(upstream_meta, dict):
        print(f"ERROR: failed to load upstream repo {args.repo}: {err}", file=sys.stderr)
        return 1

    branch = args.branch or upstream_meta.get("default_branch") or "main"
    upstream_meta["default_branch"] = branch

    head_data, err = gh_api(f"repos/{args.repo}/commits/{branch}")
    if err or not isinstance(head_data, dict):
        print(f"ERROR: failed to load upstream HEAD for {branch}: {err}", file=sys.stderr)
        return 1
    upstream_head = head_data["sha"]
    first_msg = ((head_data.get("commit", {}).get("message") or "").splitlines() or [""])[0]
    m_ver = re.search(r"\b(\d+\.\d+\.\d+)\b", first_msg)
    upstream_version = m_ver.group(1) if m_ver else None

    stock_names = fetch_upstream_stock_images(args.repo, branch)
    print(f"[upstream] {args.repo}:{branch} @ {upstream_head[:7]} ({upstream_version or 'unknown'}) | stock_imgs={len(stock_names)}", flush=True)

    cache_dir = Path(args.cache_dir)
    cache_file = cache_dir / f"{args.repo.replace('/', '__')}_cache.json"
    cache = {"upstream_sha": upstream_head, "compares": {}, "releases": {}, "readmes": {}} if args.no_cache else load_cache(cache_file)
    if cache.get("upstream_sha") != upstream_head:
        print(f"[cache] upstream moved ({(cache.get('upstream_sha') or 'none')[:7]} -> {upstream_head[:7]}); invalidating compares.", flush=True)
        cache["upstream_sha"] = upstream_head
        cache["compares"] = {}

    print(f"[forks] paginating repos/{args.repo}/forks?per_page=100 ...", flush=True)
    raw_forks, err = gh_api(f"repos/{args.repo}/forks?per_page=100", paginate=True)
    if err or not isinstance(raw_forks, list):
        print(f"ERROR: failed to fetch forks: {err}", file=sys.stderr)
        return 1

    unique = {f["full_name"]: f for f in raw_forks if isinstance(f, dict) and f.get("full_name")}
    candidates = [f for f in unique.values() if (f.get("pushed_at") or "") > (f.get("created_at") or "")]
    candidates.sort(key=lambda f: f.get("pushed_at") or "", reverse=True)
    if args.max_compare > 0:
        candidates = candidates[: args.max_compare]

    print(f"[forks] total={len(unique)}, candidates(pushed>created)={len(candidates)}", flush=True)

    cache_hits = 0
    stop_flag = threading.Event()
    compares: dict[str, dict[str, Any]] = cache.setdefault("compares", {})

    def compare_one(fork: dict[str, Any]) -> tuple[dict[str, Any], bool]:
        full_name = fork["full_name"]
        owner = full_name.split("/")[0]
        f_branch = fork.get("default_branch") or "main"
        pushed_at = fork.get("pushed_at") or ""

        if fork.get("archived") or fork.get("disabled"):
            return {"full_name": full_name, "error": "archived/disabled", "ahead_by": 0}, True

        cached = compares.get(full_name)
        if cached and cached.get("branch") == f_branch and cached.get("pushed_at") == pushed_at:
            return cached, True

        if stop_flag.is_set():
            return {"full_name": full_name, "error": "stopped (rate limit)", "ahead_by": 0}, False

        data, cerr = gh_api(f"repos/{args.repo}/compare/{branch}...{owner}:{f_branch}")
        if cerr or not isinstance(data, dict):
            if cerr and "rate limit" in cerr.lower():
                stop_flag.set()
            return {"full_name": full_name, "branch": f_branch, "pushed_at": pushed_at, "error": cerr or "no data", "ahead_by": 0}, False

        ahead = int(data.get("ahead_by", 0))
        files = data.get("files") or []
        entry: dict[str, Any] = {
            "full_name": full_name,
            "owner": owner,
            "branch": f_branch,
            "stars": int(fork.get("stargazers_count", 0)),
            "forks_count": int(fork.get("forks_count", 0)),
            "pushed_at": pushed_at,
            "created_at": fork.get("created_at") or "",
            "description": fork.get("description") or "",
            "status": data.get("status"),
            "ahead_by": ahead,
            "behind_by": int(data.get("behind_by", 0)),
            "files_count": len(files),
            "crates": summarize_crates(files) if ahead > 0 else {},
            "commits": [
                {
                    "sha": (c.get("sha") or "")[:7],
                    "date": (c.get("commit", {}).get("committer", {}).get("date") or "")[:10],
                    "msg": ((c.get("commit", {}).get("message") or "").splitlines() or [""])[0][:180],
                }
                for c in (data.get("commits") or [])[:60]
            ] if ahead > 0 else [],
            "files": [
                {"filename": f.get("filename"), "status": f.get("status")}
                for f in files[:300]
            ] if ahead > 0 else [],
        }
        return entry, False

    results: list[dict[str, Any]] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.workers)) as ex:
        futs = [ex.submit(compare_one, f) for f in candidates]
        for i, fut in enumerate(concurrent.futures.as_completed(futs), 1):
            entry, was_cached = fut.result()
            results.append(entry)
            if was_cached:
                cache_hits += 1
            elif not entry.get("error"):
                compares[entry["full_name"]] = entry
            if i % 100 == 0 or i == len(candidates):
                ahead_now = sum(1 for r in results if r.get("ahead_by", 0) > 0)
                print(f"[compare] {i}/{len(candidates)} | ahead={ahead_now} | cache_hits={cache_hits}", flush=True)
                if i % 200 == 0 and rate_before["remaining"] > 0:
                    rl = get_rate_limit()
                    if 0 <= rl["remaining"] < args.rate_floor:
                        print(f"[rate] stopping early (remaining={rl['remaining']})", flush=True)
                        stop_flag.set()

    ahead_forks = [r for r in results if r.get("ahead_by", 0) > 0]
    error_forks = [r for r in results if r.get("error")]

    # Classify & extract readable feature bullets
    for f in ahead_forks:
        kind, label = classify_fork(f)
        f["_kind"] = kind
        f["_label"] = label
        f["feature_bullets"] = extract_feature_bullets(f.get("commits") or [])
    for f in error_forks:
        f["_kind"] = "excluded"
        f["_label"] = f"Archived / Error ({f['error'][:40]})"

    # Fetch releases for notable forks (also gives us release body images!)
    releases_cache: dict[str, dict[str, Any]] = cache.setdefault("releases", {})
    releases_found = 0
    if not args.skip_releases and not stop_flag.is_set():
        to_fetch = [
            f for f in ahead_forks
            if f.get("_kind") == "feature"
            or f.get("stars", 0) > 0
            or f.get("ahead_by", 0) >= args.min_ahead_release
        ]
        print(f"[releases] checking {len(to_fetch)} notable forks...", flush=True)

        def fetch_rel(f: dict[str, Any]) -> tuple[str, dict[str, Any] | None]:
            name = f["full_name"]
            pushed = f.get("pushed_at") or ""
            rc = releases_cache.get(name)
            if rc and rc.get("_pushed_at") == pushed:
                return name, rc.get("release")
            data, rerr = gh_api(f"repos/{name}/releases?per_page=1")
            if rerr or not isinstance(data, list) or not data:
                releases_cache[name] = {"_pushed_at": pushed, "release": None}
                return name, None
            r = data[0]
            rel = {
                "tag": r.get("tag_name") or "",
                "name": r.get("name") or "",
                "published_at": (r.get("published_at") or "")[:10],
                "prerelease": bool(r.get("prerelease")),
                "body_images": extract_images_from_markdown(
                    r.get("body") or "", name, f.get("branch") or "main", stock_names, args.repo
                ),
            }
            releases_cache[name] = {"_pushed_at": pushed, "release": rel}
            return name, rel

        rel_map: dict[str, dict[str, Any]] = {}
        with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.workers)) as ex:
            for name, rel in ex.map(fetch_rel, to_fetch):
                if rel:
                    rel_map[name] = rel
        for f in ahead_forks:
            if f["full_name"] in rel_map:
                f["release"] = rel_map[f["full_name"]]
                releases_found += 1

    # Discover ALL unique screenshots per feature fork (compare diff + README + release body)
    readmes_cache: dict[str, dict[str, Any]] = cache.setdefault("readmes", {})
    feature_forks = [f for f in ahead_forks if f.get("_kind") == "feature"]
    if not args.skip_images and not stop_flag.is_set() and feature_forks:
        print(f"[images] scanning READMEs & diffs for {len(feature_forks)} feature forks...", flush=True)

        def fetch_readme_imgs(f: dict[str, Any]) -> tuple[str, list[str]]:
            name = f["full_name"]
            pushed = f.get("pushed_at") or ""
            rc = readmes_cache.get(name)
            if rc and rc.get("_pushed_at") == pushed:
                return name, rc.get("images") or []
            rm, rerr = gh_api(f"repos/{name}/readme")
            imgs: list[str] = []
            if not rerr and isinstance(rm, dict) and rm.get("content"):
                try:
                    txt = base64.b64decode(rm["content"]).decode("utf-8", errors="replace")
                    imgs = extract_images_from_markdown(txt, name, f.get("branch") or "main", stock_names, args.repo)
                except Exception:
                    imgs = []
            readmes_cache[name] = {"_pushed_at": pushed, "images": imgs}
            return name, imgs

        rm_map: dict[str, list[str]] = {}
        with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.workers)) as ex:
            for name, imgs in ex.map(fetch_readme_imgs, feature_forks):
                rm_map[name] = imgs

        for f in feature_forks:
            combined = []
            combined.extend(collect_diff_images(f, stock_names, args.repo))
            combined.extend(rm_map.get(f["full_name"]) or [])
            if f.get("release"):
                combined.extend(f["release"].get("body_images") or [])
            f["screenshots"] = dedupe_urls(combined)
    else:
        for f in feature_forks:
            f["screenshots"] = dedupe_urls(collect_diff_images(f, stock_names, args.repo))

    save_cache(cache_file, cache)

    generated_at = dt.datetime.now().astimezone()
    ts = generated_at.strftime("%Y-%m-%d_%H%M")
    snapshot_path = cache_dir / f"forks_snapshot_{ts}.json"
    snapshot_path.write_text(json.dumps(ahead_forks, indent=2, ensure_ascii=False), encoding="utf-8")

    out_path = Path(args.out) if args.out else Path("docs") / f"forks_report_{ts}.md"
    html_path = Path(args.html_out) if args.html_out else out_path.with_suffix(".html")

    if args.download_images and feature_forks:
        assets_dir = Path(args.assets_dir).resolve()
        report_dir = out_path.resolve().parent
        print(f"[download] saving screenshots to {assets_dir} ...", flush=True)
        download_screenshots(feature_forks, assets_dir, report_dir, workers=args.workers)
        if not args.no_html:
            embed_inline_thumbnails(feature_forks, report_dir)

    excluded_forks = [f for f in ahead_forks if f.get("_kind") == "excluded"] + error_forks
    stats = {
        "total_fetched": len(unique),
        "candidates": len(candidates),
        "cache_hits": cache_hits,
        "ahead_count": len(ahead_forks),
        "releases_found": releases_found,
    }

    out_path.parent.mkdir(parents=True, exist_ok=True)
    report_md = render_markdown(
        repo=args.repo,
        upstream_meta=upstream_meta,
        upstream_head=upstream_head,
        upstream_version=upstream_version,
        stats=stats,
        ahead_forks=ahead_forks,
        excluded_forks=excluded_forks,
        generated_at=generated_at,
        html_name=None if args.no_html else html_path.name,
    )
    out_path.write_text(report_md, encoding="utf-8")

    if not args.no_html:
        html_path.parent.mkdir(parents=True, exist_ok=True)
        report_html = render_html(
            repo=args.repo,
            upstream_meta=upstream_meta,
            upstream_head=upstream_head,
            upstream_version=upstream_version,
            stats=stats,
            ahead_forks=ahead_forks,
            excluded_forks=excluded_forks,
            generated_at=generated_at,
        )
        html_path.write_text(report_html, encoding="utf-8")

    rate_after = get_rate_limit()
    print(f"[done] markdown={out_path}", flush=True)
    if not args.no_html:
        print(f"[done] html={html_path}", flush=True)
    print(f"[done] snapshot={snapshot_path}", flush=True)
    print(f"[rate] remaining={rate_after['remaining']}/{rate_after['limit']}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

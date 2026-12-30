//! Obsidian vault discovery, Markdown note parsing/rendering, and embed helpers.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObsidianVault {
    pub id: String,
    pub name: String,
    pub path: String,
    pub open: bool,
    pub ts: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuickNote {
    /// Stable runtime id: file path in `PerNote` mode, `"n0"`, `"n1"`, ... in `SingleFile` mode.
    pub id: String,
    /// Backing `.md` file path in `PerNote` mode.
    pub file: Option<String>,
    pub title: String,
    pub source: String,
    /// Session-only app id/aumid for showing the source app icon; not written to Markdown.
    pub source_id: String,
    pub created: String,
    pub body: String,
}

impl QuickNote {
    pub fn is_empty(&self) -> bool {
        self.title.trim().is_empty() && self.body.trim().is_empty() && self.source.trim().is_empty()
    }
    /// Short single-line heading for lists and previews.
    pub fn heading(&self) -> String {
        let t = self.title.trim();
        if !t.is_empty() {
            return t.to_string();
        }
        self.body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().to_string()
    }
}

/// Extract the final folder name from a Windows or POSIX path.
pub fn vault_name(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// Parse `%APPDATA%\obsidian\obsidian.json` into vaults sorted by open state, recency, and name.
pub fn parse_obsidian_vaults(json: &str) -> Vec<ObsidianVault> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(json.trim_start_matches('\u{feff}')) else {
        return vec![];
    };
    let Some(map) = val.get("vaults").and_then(|v| v.as_object()) else {
        return vec![];
    };
    let mut out: Vec<ObsidianVault> = map
        .iter()
        .filter_map(|(id, entry)| {
            let path = entry.get("path")?.as_str()?.trim();
            if path.is_empty() {
                return None;
            }
            Some(ObsidianVault {
                id: id.clone(),
                name: vault_name(path),
                path: path.to_string(),
                open: entry.get("open").and_then(|v| v.as_bool()).unwrap_or(false),
                ts: entry.get("ts").and_then(|v| v.as_i64()).unwrap_or(0),
            })
        })
        .collect();
    out.sort_by(|a, b| (!a.open).cmp(&(!b.open)).then(b.ts.cmp(&a.ts)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

/// Parse `<vault>/.obsidian/app.json` for `"attachmentFolderPath"`.
pub fn parse_attachment_folder(app_json: &str) -> Option<String> {
    let val = serde_json::from_str::<serde_json::Value>(app_json.trim_start_matches('\u{feff}')).ok()?;
    let raw = val.get("attachmentFolderPath")?.as_str()?.trim();
    (!raw.is_empty()).then(|| raw.to_string())
}

/// Resolve the attachment folder matching Obsidian's `attachmentFolderPath` rules.
pub fn resolve_attachment_dir(vault: &Path, note_folder: &str, cfg_attach: Option<&str>) -> PathBuf {
    let folder = note_folder.trim().trim_matches(['/', '\\']);
    let note_dir = if folder.is_empty() { vault.to_path_buf() } else { vault.join(folder) };
    let Some(raw) = cfg_attach.map(str::trim).filter(|s| !s.is_empty()) else {
        return note_dir.join("attachments");
    };
    if raw == "." || raw == "./" || raw == ".\\" {
        return note_dir;
    }
    if let Some(rest) = raw.strip_prefix("./").or_else(|| raw.strip_prefix(".\\")) {
        let rest = rest.trim_matches(['/', '\\']);
        return if rest.is_empty() { note_dir } else { note_dir.join(rest) };
    }
    if raw == "/" || raw == "\\" {
        return vault.to_path_buf();
    }
    let clean = raw.trim_matches(['/', '\\']);
    if clean.is_empty() {
        vault.to_path_buf()
    } else {
        vault.join(clean)
    }
}

fn looks_like_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 16
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && b[10] == b' '
        && b[11..13].iter().all(u8::is_ascii_digit)
        && b[13] == b':'
        && b[14..16].iter().all(u8::is_ascii_digit)
}

/// Split a single Markdown file on standalone `---` horizontal rule lines.
pub fn parse_single_file(text: &str) -> Vec<QuickNote> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut chunks = vec![];
    let mut cur = Vec::<&str>::new();
    for line in normalized.split('\n') {
        if line.trim() == "---" {
            let block = cur.join("\n");
            if !block.trim().is_empty() {
                chunks.push(block);
            }
            cur.clear();
        } else {
            cur.push(line);
        }
    }
    let tail = cur.join("\n");
    if !tail.trim().is_empty() {
        chunks.push(tail);
    }
    chunks.into_iter().enumerate().map(|(i, b)| parse_note_block(&b, format!("n{i}"))).collect()
}

/// Parse one note block while preserving plain user text verbatim when no heading/meta exists.
pub fn parse_note_block(block: &str, id: String) -> QuickNote {
    let normalized = block.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let start = lines.iter().position(|l| !l.trim().is_empty()).unwrap_or(lines.len());
    let end = lines.iter().rposition(|l| !l.trim().is_empty()).map_or(start, |i| i + 1);
    let lines = &lines[start..end];
    if lines.is_empty() {
        return QuickNote { id, ..Default::default() };
    }
    let mut idx = 0;
    let mut title = String::new();
    if let Some(rest) = lines[0].strip_prefix("### ").or_else(|| lines[0].strip_prefix("## ")).or_else(|| lines[0].strip_prefix("# ")) {
        title = rest.trim().to_string();
        idx = 1;
    }
    let mut meta_idx = idx;
    while meta_idx < lines.len() && lines[meta_idx].trim().is_empty() {
        meta_idx += 1;
    }
    let mut source = String::new();
    let mut created = String::new();
    if meta_idx < lines.len() {
        let trimmed = lines[meta_idx].trim();
        if let Some(inner) = trimmed.strip_prefix('_').and_then(|s| s.strip_suffix('_')).filter(|s| !s.is_empty()) {
            if let Some(rest) = inner.strip_prefix("Source: ") {
                if let Some((src, when)) = rest.split_once(" · ") {
                    source = src.trim().to_string();
                    created = when.trim().to_string();
                } else {
                    source = rest.trim().to_string();
                }
                idx = meta_idx + 1;
            } else if looks_like_timestamp(inner) {
                created = inner.trim().to_string();
                idx = meta_idx + 1;
            }
        }
    }
    if idx < lines.len() && lines[idx].trim().is_empty() {
        idx += 1;
    }
    let body = if idx < lines.len() { lines[idx..].join("\n") } else { String::new() };
    QuickNote { id, file: None, title, source, source_id: String::new(), created, body }
}

/// Render one note block to clean Obsidian Markdown.
pub fn render_note_block(note: &QuickNote) -> String {
    let mut parts = vec![];
    let title = note.title.trim();
    if !title.is_empty() {
        parts.push(format!("### {title}"));
    }
    let source = note.source.trim();
    let created = note.created.trim();
    let meta = match (!source.is_empty(), !created.is_empty()) {
        (true, true) => Some(format!("_Source: {source} · {created}_")),
        (true, false) => Some(format!("_Source: {source}_")),
        (false, true) => Some(format!("_{created}_")),
        (false, false) => None,
    };
    if let Some(m) = meta {
        parts.push(m);
    }
    let body = note.body.trim_end();
    if !body.is_empty() {
        if !parts.is_empty() {
            parts.push(String::new());
        }
        parts.push(body.to_string());
    }
    parts.join("\n")
}

/// Render all non-empty notes into a single `.md` file separated by `---`.
pub fn render_single_file(notes: &[QuickNote]) -> String {
    let blocks: Vec<String> = notes.iter().filter(|n| !n.is_empty()).map(render_note_block).filter(|s| !s.is_empty()).collect();
    if blocks.is_empty() {
        String::new()
    } else {
        format!("{}\n", blocks.join("\n\n---\n\n"))
    }
}

/// Strip Windows-disallowed filename characters, collapse whitespace, and cap length.
pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') { ' ' } else { c }).collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(['.', ' ']);
    trimmed.chars().take(60).collect::<String>().trim_end_matches(['.', ' ']).to_string()
}

/// Build a safe `.md` filename for `PerNote` mode.
pub fn note_filename(title: &str, stamp: &str) -> String {
    let clean = sanitize_filename(title);
    if clean.is_empty() {
        format!("Quick Note {stamp}.md")
    } else {
        format!("{stamp} {clean}.md")
    }
}

fn is_image_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"].iter().any(|ext| low.ends_with(ext))
}

/// Extract deduplicated image targets from Obsidian `![[...]]` embeds.
pub fn extract_embeds(body: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = body;
    while let Some(start) = rest.find("![[") {
        rest = &rest[start + 3..];
        let Some(end) = rest.find("]]") else { break };
        let inner = &rest[..end];
        rest = &rest[end + 2..];
        let target = inner.split('|').next().unwrap_or("").trim();
        if !target.is_empty() && is_image_name(target) && !out.iter().any(|x| x == target) {
            out.push(target.to_string());
        }
    }
    out
}

/// Append an Obsidian image embed cleanly on its own line.
pub fn append_embed(body: &str, filename: &str) -> String {
    let trimmed = body.trim_end();
    if trimmed.is_empty() {
        format!("![[{filename}]]")
    } else {
        format!("{trimmed}\n![[{filename}]]")
    }
}

/// Remove all `![[filename]]` (or `![[filename|...]]`) embeds and collapse extra blank lines.
pub fn remove_embed(body: &str, filename: &str) -> String {
    let mut kept = Vec::new();
    let mut prev_blank = false;
    for line in body.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let mut rebuilt = String::with_capacity(line.len());
        let mut rest = line;
        let mut removed_here = false;
        while let Some(start) = rest.find("![[") {
            rebuilt.push_str(&rest[..start]);
            let after_open = &rest[start + 3..];
            if let Some(end) = after_open.find("]]") {
                let inner = &after_open[..end];
                let target = inner.split('|').next().unwrap_or("").trim();
                if target == filename {
                    removed_here = true;
                } else {
                    rebuilt.push_str("![[");
                    rebuilt.push_str(inner);
                    rebuilt.push_str("]]");
                }
                rest = &after_open[end + 2..];
            } else {
                rebuilt.push_str("![[");
                rest = after_open;
                break;
            }
        }
        rebuilt.push_str(rest);
        if removed_here && rebuilt.trim().is_empty() {
            continue;
        }
        let is_blank = rebuilt.trim().is_empty();
        if is_blank && prev_blank {
            continue;
        }
        prev_blank = is_blank;
        kept.push(if removed_here { rebuilt.trim_end().to_string() } else { rebuilt });
    }
    kept.join("\n").trim_matches('\n').to_string()
}

/// Build an `obsidian://open?path=...` URI from a Windows or POSIX file path.
pub fn obsidian_uri(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    format!("obsidian://open?path={}", crate::search::encode(&slashed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sorts_obsidian_vaults() {
        let json = r#"{
            "vaults": {
                "a1": { "path": "C:\\Users\\me\\Alpha\\", "ts": 100 },
                "b2": { "path": "D:/Notes/Work", "ts": 500, "open": true },
                "c3": { "path": "C:\\Users\\me\\Zeta", "ts": 300 },
                "bad": { "path": "   " }
            }
        }"#;
        let v = parse_obsidian_vaults(json);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].name, "Work");
        assert!(v[0].open);
        assert_eq!(v[1].name, "Zeta");
        assert_eq!(v[2].name, "Alpha");
    }

    #[test]
    fn resolves_attachment_folder_rules() {
        let vault = Path::new("V");
        assert_eq!(parse_attachment_folder(r#"{"attachmentFolderPath":"./assets"}"#).as_deref(), Some("./assets"));
        assert_eq!(parse_attachment_folder(r#"{}"#), None);
        assert_eq!(resolve_attachment_dir(vault, "00-Inbox", None), vault.join("00-Inbox").join("attachments"));
        assert_eq!(resolve_attachment_dir(vault, "00-Inbox", Some(".")), vault.join("00-Inbox"));
        assert_eq!(resolve_attachment_dir(vault, "00-Inbox", Some("./assets")), vault.join("00-Inbox").join("assets"));
        assert_eq!(resolve_attachment_dir(vault, "00-Inbox", Some("/")), vault);
        assert_eq!(resolve_attachment_dir(vault, "00-Inbox", Some("99-Attachments")), vault.join("99-Attachments"));
    }

    #[test]
    fn single_file_round_trips_and_preserves_plain_text() {
        let notes = vec![
            QuickNote {
                id: "n0".into(),
                file: None,
                title: "Songs to acquire".into(),
                source: "Spotify".into(),
                source_id: "sp".into(),
                created: "2026-12-29 11:05".into(),
                body: "Run this town - Rihanna\nFlowers - Miley Cyrus".into(),
            },
            QuickNote {
                id: "n1".into(),
                file: None,
                title: String::new(),
                source: String::new(),
                source_id: String::new(),
                created: "2026-12-28 09:00".into(),
                body: "Just a timestamped note".into(),
            },
            QuickNote { id: "n2".into(), file: None, title: String::new(), source: "Edge".into(), source_id: String::new(), created: String::new(), body: "Source only".into() },
            QuickNote { id: "n3".into(), ..Default::default() },
        ];
        let md = render_single_file(&notes);
        assert_eq!(
            md,
            "### Songs to acquire\n_Source: Spotify · 2026-12-29 11:05_\n\nRun this town - Rihanna\nFlowers - Miley Cyrus\n\n---\n\n_2026-12-28 09:00_\n\nJust a timestamped note\n\n---\n\n_Source: Edge_\n\nSource only\n"
        );
        let parsed = parse_single_file(&md);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].title, "Songs to acquire");
        assert_eq!(parsed[0].source, "Spotify");
        assert_eq!(parsed[0].created, "2026-12-29 11:05");
        assert_eq!(parsed[0].body, "Run this town - Rihanna\nFlowers - Miley Cyrus");
        assert_eq!(parsed[1].title, "");
        assert_eq!(parsed[1].created, "2026-12-28 09:00");
        assert_eq!(parsed[1].body, "Just a timestamped note");
        assert_eq!(parsed[2].source, "Edge");
        assert_eq!(parsed[2].created, "");

        let plain = parse_single_file("Typed directly in Obsidian\nline 2\n\n---\n\nAnother block");
        assert_eq!(plain.len(), 2);
        assert_eq!(plain[0].body, "Typed directly in Obsidian\nline 2");
        assert_eq!(plain[1].body, "Another block");
    }

    #[test]
    fn sanitizes_filenames_and_embeds() {
        assert_eq!(sanitize_filename("  a<b>c:d\"e/f\\g|h?i*j... "), "a b c d e f g h i j");
        assert_eq!(note_filename("My/Note?", "2026-12-29 110500"), "2026-12-29 110500 My Note.md");
        assert_eq!(note_filename("   ", "2026-12-29 110500"), "Quick Note 2026-12-29 110500.md");

        let body = append_embed("Look:", "shot 1.png");
        let body = append_embed(&body, "shot 2.jpg");
        let body = format!("{body}\n![[other.md]]\n![[shot 1.png|300]]");
        assert_eq!(extract_embeds(&body), vec!["shot 1.png", "shot 2.jpg"]);
        assert_eq!(remove_embed(&body, "shot 1.png"), "Look:\n![[shot 2.jpg]]\n![[other.md]]");
        assert_eq!(obsidian_uri(r"C:\Vault\00-Inbox\Quick Notes.md"), "obsidian://open?path=C%3A%2FVault%2F00-Inbox%2FQuick%20Notes.md");
    }
}

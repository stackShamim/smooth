//! Reads Windows Phone Link's Start Menu companion card (`StartMenuCompanion.json`).
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneAction {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneRecent {
    pub app: String,
    pub sub: String,
    pub preview: String,
    pub package: String,
    pub ago: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneLink {
    pub name: String,
    pub os: String,
    pub device_id: String,
    pub connected: bool,
    pub bluetooth: Option<bool>,
    pub battery: Option<u8>,
    pub screen_url: String,
    pub open_url: String,
    pub features: Vec<PhoneAction>,
    pub recent: Vec<PhoneRecent>,
    /// File modification timestamp (Unix seconds, UTC).
    pub synced_at: i64,
}

impl PhoneLink {
    pub fn parse(raw: &str, synced_at: i64) -> Option<Self> {
        let root: Value = serde_json::from_str(raw).ok()?;
        let mut out = PhoneLink { synced_at, ..Default::default() };

        if let Some(speak) = root.get("speak").and_then(Value::as_str) {
            let lower = speak.to_lowercase();
            if lower.contains("connected") && !lower.contains("disconnected") && !lower.contains("not connected") {
                out.connected = true;
            }
            if let Some((head, _)) = speak.split_once(" - ") {
                let head = head.trim();
                if !head.is_empty() {
                    out.name = head.to_string();
                }
            }
        }

        if let Some(tag) = root.pointer("/companionProperties/tag").and_then(Value::as_str) {
            out.os = tag
                .strip_prefix("device-")
                .unwrap_or(tag)
                .trim()
                .to_ascii_uppercase();
        }

        if let Some(actions) = root.get("companionActions").and_then(Value::as_array) {
            for a in actions {
                let title = a.get("title").and_then(Value::as_str).unwrap_or("");
                let url = a.get("url").and_then(Value::as_str).unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                if out.device_id.is_empty() {
                    if let Some(id) = query_param(url, "deviceid") {
                        out.device_id = id;
                    }
                }
                if out.screen_url.is_empty() && (url.starts_with("ms-phone:remoting") || title.eq_ignore_ascii_case("Open phone screen")) {
                    out.screen_url = url.to_string();
                } else if out.open_url.is_empty() && (url.starts_with("ms-phone:?") || title.eq_ignore_ascii_case("Open Phone Link")) {
                    out.open_url = url.to_string();
                }
            }
        }

        if let Some(body) = root.get("body").and_then(Value::as_array) {
            for node in body {
                walk(node, &mut out, None);
            }
        }

        if out.open_url.is_empty() {
            out.open_url = "ms-phone:".to_string();
        }
        if out.name.is_empty() && out.features.is_empty() && out.recent.is_empty() {
            return None;
        }
        Some(out)
    }

    pub fn short_id(&self) -> String {
        self.device_id.chars().take(8).collect()
    }
}

fn walk(v: &Value, out: &mut PhoneLink, section: Option<&str>) {
    let Some(obj) = v.as_object() else { return };
    let typ = obj.get("type").and_then(Value::as_str).unwrap_or("");
    let title_attr = obj.get("title").and_then(Value::as_str);
    let next_section = match title_attr {
        Some("Features") => Some("Features"),
        Some("Recent") => Some("Recent"),
        _ => section,
    };

    if let Some(tip) = obj.get("tooltip").and_then(Value::as_str) {
        let lower = tip.to_lowercase();
        if lower.contains("connected to your pc") {
            out.connected = true;
        } else if lower.contains("disconnected") || lower.contains("offline") {
            out.connected = false;
        }
        if lower.contains("bluetooth") {
            out.bluetooth = Some(!lower.contains("off") && !lower.contains("disabled"));
        }
        if out.battery.is_none() && lower.contains("battery") {
            out.battery = parse_percent(tip);
        }
    }

    if typ == "TextBlock" {
        if let Some(text) = obj.get("text").and_then(Value::as_str) {
            let trimmed = text.trim();
            if obj.get("weight").and_then(Value::as_str) == Some("Bolder")
                && obj.get("horizontalAlignment").and_then(Value::as_str) == Some("Center")
                && !trimmed.is_empty()
            {
                out.name = trimmed.to_string();
            }
            if out.battery.is_none() && trimmed.ends_with('%') && trimmed.len() <= 4 {
                out.battery = parse_percent(trimmed);
            }
        }
    }

    if let Some(sel) = obj.get("selectAction").and_then(Value::as_object) {
        if let Some(url) = sel.get("url").and_then(Value::as_str) {
            if out.device_id.is_empty() {
                if let Some(id) = query_param(url, "deviceid") {
                    out.device_id = id;
                }
            }
            if out.screen_url.is_empty() && url.contains("packagename=yourphone.phonescreen") {
                out.screen_url = url.to_string();
            }
            match next_section {
                Some("Features") => {
                    let mut texts = vec![];
                    collect_texts(v, &mut texts);
                    let label = texts.into_iter().find(|t| !t.is_empty()).unwrap_or_else(|| {
                        sel.get("title")
                            .and_then(Value::as_str)
                            .and_then(|s| s.split('.').next())
                            .unwrap_or("Open")
                            .trim()
                            .to_string()
                    });
                    if !out.features.iter().any(|f| f.title == label) {
                        out.features.push(PhoneAction { title: label, url: url.to_string() });
                    }
                    return;
                }
                Some("Recent") => {
                    let mut texts = vec![];
                    collect_texts(v, &mut texts);
                    let app = texts.first().cloned().unwrap_or_default();
                    let sub = texts.get(1).cloned().unwrap_or_default();
                    let package = query_param(url, "packagename").unwrap_or_default();
                    let (preview, ago) = obj.get("preview").map(parse_preview).unwrap_or_default();
                    if !app.is_empty() {
                        out.recent.push(PhoneRecent { app, sub, preview, package, ago, url: url.to_string() });
                    }
                    return;
                }
                _ => {}
            }
        }
    }

    for key in ["items", "columns", "body"] {
        if let Some(arr) = obj.get(key).and_then(Value::as_array) {
            for child in arr {
                walk(child, out, next_section);
            }
        }
    }
}

fn collect_texts(v: &Value, out: &mut Vec<String>) {
    let Some(obj) = v.as_object() else { return };
    if obj.get("type").and_then(Value::as_str) == Some("TextBlock") {
        if let Some(t) = obj.get("text").and_then(Value::as_str) {
            let t = t.trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
    }
    for key in ["items", "columns", "body"] {
        if let Some(arr) = obj.get(key).and_then(Value::as_array) {
            for child in arr {
                collect_texts(child, out);
            }
        }
    }
}

fn parse_preview(v: &Value) -> (String, String) {
    let mut headings = vec![];
    collect_styled(v, "previewHeading", &mut headings);
    let preview = headings.first().cloned().unwrap_or_default();
    let ago = if headings.len() >= 2 { headings.last().cloned().unwrap_or_default() } else { String::new() };
    (preview, ago)
}

fn collect_styled(v: &Value, style: &str, out: &mut Vec<String>) {
    let Some(obj) = v.as_object() else { return };
    if obj.get("type").and_then(Value::as_str) == Some("TextBlock")
        && obj.get("customStyle").and_then(Value::as_str) == Some(style)
    {
        if let Some(t) = obj.get("text").and_then(Value::as_str) {
            let clean = t.replace('\u{00A0}', " ").trim().to_string();
            if !clean.is_empty() {
                out.push(clean);
            }
        }
    }
    for key in ["items", "columns", "body"] {
        if let Some(arr) = obj.get(key).and_then(Value::as_array) {
            for child in arr {
                collect_styled(child, style, out);
            }
        }
    }
}

fn parse_percent(s: &str) -> Option<u8> {
    let idx = s.find('%')?;
    let digits: String = s[..idx].chars().rev().take_while(|c| c.is_ascii_digit()).collect::<String>().chars().rev().collect();
    let n: u8 = digits.parse().ok()?;
    (n <= 100).then_some(n)
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let (_, query) = url.split_once('?')?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k.eq_ignore_ascii_case(key) && !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_start_menu_companion_json() {
        let sample = r#"{
            "speak": "Xiaomi 14T - Connected to your PC",
            "companionProperties": { "tag": "device-android" },
            "body": [
                { "type": "TextBlock", "text": "Xiaomi 14T", "weight": "Bolder", "horizontalAlignment": "Center" },
                { "type": "Image", "tooltip": "Bluetooth on your mobile device is turned on" },
                { "type": "Image", "tooltip": "Battery 79% remaining" },
                {
                    "type": "Container",
                    "title": "Features",
                    "items": [
                        {
                            "type": "ColumnSet",
                            "columns": [{ "type": "Column", "items": [{ "type": "TextBlock", "text": "Messages" }] }],
                            "selectAction": { "type": "Action.OpenUrl", "url": "ms-phone:messages?ref=StartMenu" }
                        }
                    ]
                },
                {
                    "type": "Container",
                    "title": "Recent",
                    "items": [
                        {
                            "type": "ColumnSet",
                            "columns": [{ "type": "Column", "items": [{ "type": "TextBlock", "text": "Gmail" }, { "type": "TextBlock", "text": "1 new notification" }] }],
                            "selectAction": { "type": "Action.OpenUrl", "url": "ms-phone:remoting?deviceid=fa2c5a43-4668&packagename=com.google.android.gm" },
                            "preview": { "body": [
                                { "type": "TextBlock", "text": "Alice", "customStyle": "previewHeading" },
                                { "type": "TextBlock", "text": "12m ago", "customStyle": "previewHeading" }
                            ] }
                        }
                    ]
                }
            ],
            "companionActions": [
                { "title": "Open Phone Link", "url": "ms-phone:?ref=StartMenu" },
                { "title": "Open phone screen", "url": "ms-phone:remoting?deviceid=fa2c5a43-4668&packagename=yourphone.phonescreen" }
            ]
        }"#;
        let p = PhoneLink::parse(sample, 1000).unwrap();
        assert_eq!(p.name, "Xiaomi 14T");
        assert_eq!(p.os, "ANDROID");
        assert!(p.connected);
        assert_eq!(p.bluetooth, Some(true));
        assert_eq!(p.battery, Some(79));
        assert_eq!(p.short_id(), "fa2c5a43");
        assert_eq!(p.features.len(), 1);
        assert_eq!(p.features[0].title, "Messages");
        assert_eq!(p.recent.len(), 1);
        assert_eq!(p.recent[0].app, "Gmail");
        assert_eq!(p.recent[0].package, "com.google.android.gm");
        assert_eq!(p.recent[0].preview, "Alice");
        assert_eq!(p.recent[0].ago, "12m ago");
    }
}

//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, vault, wins};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Are they seen on a light ground? Some apps have another picture for it.
pub static LIGHT: AtomicBool = AtomicBool::new(false);

/// Do full squares get round corners?
pub static ROUND: AtomicBool = AtomicBool::new(false);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// Built-in AI provider logos.
pub const AI: &str = "ai:";

/// Built-in logo key for known AI providers (Antigravity, Claude, OpenAI/Codex).
pub fn ai_key(maker: &str, name: &str, dark: bool) -> Option<&'static str> {
    let m = maker.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    if m.contains("antigravity") || n.contains("antigravity") {
        Some("ai:antigravity")
    } else if m.contains("claude") || m.contains("anthropic") || n.contains("claude") {
        Some("ai:claude")
    } else if m.contains("codex") || m.contains("openai") || m.contains("chatgpt") || n.contains("codex") || n.contains("openai") {
        Some(if dark { "ai:openai:dark" } else { "ai:openai:light" })
    } else {
        None
    }
}

fn tint(mut p: Pixels, r: u8, g: u8, b: u8) -> Pixels {
    for q in p.bgra.as_chunks_mut::<4>().0 {
        let a = q[3] as u32;
        q[0] = (b as u32 * a / 255) as u8;
        q[1] = (g as u32 * a / 255) as u8;
        q[2] = (r as u32 * a / 255) as u8;
    }
    p
}

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(brand) = key.strip_prefix(AI) {
        return match brand {
            "antigravity" => image::decode(include_bytes!("../res/antigravity.png"), 64).ok(),
            "claude" => image::decode(include_bytes!("../res/claude.png"), 64).ok().map(|p| tint(p, 217, 119, 87)),
            "openai:dark" => image::decode(include_bytes!("../res/openai.png"), 64).ok().map(|p| tint(p, 245, 245, 245)),
            "openai:light" => image::decode(include_bytes!("../res/openai.png"), 64).ok().map(|p| tint(p, 30, 30, 30)),
            _ => None,
        };
    }
    // Windows cannot look into the pictures that were copied.
    let ours = |p, max| vault::ours(p).then(|| image::decode(&vault::read(p).ok()?, max).ok()).flatten();
    if let Some(p) = key.strip_prefix("preview:") {
        return ours(p, 256).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix(BIG) {
        let big = crate::jobs::BIG;
        return ours(p, big).or_else(|| image::load(p, big).ok()).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let round = |p| if ROUND.load(Relaxed) { image::round_off(p) } else { p };
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, SIZE.load(Relaxed).max(96) as u32).ok().map(round);
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| matches!(ext.as_str(), "exe" | "lnk") && !apps::has_icon(key)).and_then(wins::icon);
    let app = || apps::icon(key, SIZE.load(Relaxed), LIGHT.load(Relaxed));
    own.or_else(app).or_else(|| apps::sender_icon(key)).or_else(|| window.and_then(wins::icon)).map(round)
}

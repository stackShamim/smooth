//! Unified floating notification renderer: animated top pill island (`Corner::TopCenter`)
//! and stacked corner cards (`TopLeft` / `TopRight` / `BottomLeft` / `BottomRight`), both with
//! optional glowing countdown rings and full inline action parity.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::Corner;
use smooth_core::i18n::tr;
use smooth_core::island::Metrics;
use smooth_core::rect;

pub const CORNER_GAP: f32 = 10.0;

pub fn is_island(st: &State) -> bool {
    st.floating_card() == Some(Corner::TopCenter)
}

pub fn metrics(st: &State, bar_top: bool) -> Metrics {
    let strip = if bar_top { crate::layout::strip(st) } else { 0.0 };
    Metrics::new(st.cfg.alerts.island_size, st.cfg.bar.edge, strip)
}

/// Center `(cx, cy)` and radius `r` of the countdown ring on a corner card (`note.rs` icon at 16,16,36,36).
pub fn corner_ring_bounds() -> (f32, f32, f32) {
    (34.0, 34.0, 22.0)
}

pub fn pill_width(ni: &NotifIsland, sh: &Shared, ctx: Ctx, m: Metrics) -> f32 {
    let n = &ni.toast.note;
    let title = if n.title.is_empty() { &n.app } else { &n.title };
    let body = n.body.replace('\n', " · ");
    let title_w = sh.measure(title, 13.5 * m.factor, 600, None).0;
    let body_w = sh.measure(&body, 12.5 * m.factor, 400, None).0;
    let action_w = super::note::extra(sh, &ni.toast).map_or(0.0, |e| e.3 + 10.0) + if matches!(ni.toast.to, To::File(_)) { 34.0 } else { 0.0 };
    m.pill_width(title_w.max(body_w) + 2.0 + action_w, ctx.w)
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, seq: u64) -> (f32, f32) {
    let Some(ni) = st.notif_islands.iter().find(|i| i.seq == seq) else {
        let m = metrics(st, false);
        return (m.orb, m.orb);
    };
    if !is_island(st) {
        return super::note::size_toast(sh, &ni.toast);
    }
    let m = metrics(st, false);
    let pw = pill_width(ni, sh, ctx, m);
    let (r, _) = m.shape(ni.phase, ctx.w, pw);
    (r.w, r.h)
}

/// Extract a vivid, readable ring accent colour from the notification's app icon (or sender avatar),
/// falling back to the theme accent for Stacked's own alerts or monochrome icons.
pub fn ring_color(st: &State, n: &smooth_platform::notify::Note) -> smooth_core::color::Color {
    if let Some(picked) = smooth_core::color::Color::parse(&n.body) {
        return smooth_core::color::readable(picked);
    }
    let bmp = n.face.as_ref().and_then(|f| st.icon(&format!("{}{}", crate::icons::FACE, f.path))).or_else(|| {
        let sender = st.sender(n);
        (!sender.is_empty()).then(|| st.icon(&sender)).flatten()
    });
    if let Some(b) = bmp {
        let mut rgba = Vec::with_capacity(b.bgra.len());
        for p in b.bgra.as_chunks::<4>().0 {
            let a = p[3];
            if a > 0 {
                let (r, g, bl) = ((p[2] as u16 * 255 / a as u16).min(255) as u8, (p[1] as u16 * 255 / a as u16).min(255) as u8, (p[0] as u16 * 255 / a as u16).min(255) as u8);
                rgba.extend_from_slice(&[r, g, bl, a]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
        if let Some(col) = smooth_core::color::accent(&rgba) {
            return smooth_core::color::readable(col);
        }
    }
    st.pal.accent
}

pub fn draw(ui: &mut Ui, seq: u64) {
    let (st, c) = (ui.st, ui.c);
    let Some(ni) = st.notif_islands.iter().find(|i| i.seq == seq).cloned() else { return };
    if !is_island(st) {
        super::note::draw_toast(ui, &ni.toast, Act::IslandDismiss(seq));
        return;
    }

    let n = &ni.toast.note;
    let a = ui.p.area();
    let m = metrics(st, false);

    let act = match &ni.toast.to {
        To::Sender if n.id == 0 => Act::IslandDismiss(seq),
        To::Sender | To::Flash | To::Timer(_) | To::Event(_) => Act::NoteOpen(n.id),
        To::Thread(id) => Act::Agent(id.clone()),
        To::File(p) if smooth_core::downloads::starts_something(p) => Act::Reveal(p.clone()),
        To::File(p) => Act::Url(p.clone()),
        To::Update => Act::Open(What::Update),
    };
    let label = format!("{}: {}. {}", n.app, n.title, n.body);
    let s = ui.spot(a, &label, a.h / 2.0, act);
    s.alt = Act::IslandDismiss(seq);
    s.detail = tr("Notifications").into();

    if ni.phase.is_orb() {
        super::note::face(ui, &ni.toast, a);
        return;
    }

    let (rcx, rcy, rr) = m.ring_bounds();
    let icon_box = rect(rcx - rr, rcy - rr, rr * 2.0, rr * 2.0);
    super::note::face(ui, &ni.toast, icon_box);

    let gap = (13.0 * m.factor).round();
    let mut right_edge = a.w - (16.0 * m.factor).round();
    if let Some((label, name, extra_act, w)) = super::note::extra(ui.p.shared(), &ni.toast) {
        let bx = right_edge - w;
        ui.button(rect(bx, ((a.h - 28.0) / 2.0).round(), w, 28.0), None, &label, Kind::Normal, extra_act).label = name.into();
        right_edge = bx - 10.0;
    }
    if let To::File(p) = &ni.toast.to {
        let bx = right_edge - 28.0;
        ui.icon_button(rect(bx, ((a.h - 28.0) / 2.0).round(), 28.0, 28.0), g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()));
        right_edge = bx - 6.0;
    }

    let tx = icon_box.right() + gap;
    let tw = (right_edge - tx).max(0.0);
    if tw > 8.0 {
        let title = if n.title.is_empty() { &n.app } else { &n.title };
        let body = n.body.replace('\n', " · ");
        let title_sz = 13.5 * m.factor;
        let body_sz = 12.5 * m.factor;
        if body.is_empty() {
            ui.text(title, rect(tx, 0.0, tw, a.h), title_sz, 600, c.text);
        } else {
            let top = ((a.h - (20.0 + 18.0) * m.factor) / 2.0).round();
            ui.text(title, rect(tx, top, tw, 20.0 * m.factor), title_sz, 600, c.text);
            ui.text(&body, rect(tx, top + 20.0 * m.factor, tw, 18.0 * m.factor), body_sz, 400, c.dim);
        }
    }
}

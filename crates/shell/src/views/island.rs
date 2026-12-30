//! Single unified floating notification component used for ALL positions
//! (`TopCenter` and all four corners: `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`).
//! Only the screen anchor position differs — shape, countdown ring, inline actions,
//! dismiss button, and lifecycle animation are identical everywhere.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::Edge;
use smooth_core::i18n::tr;
use smooth_core::island::Metrics;
use smooth_core::rect;

pub const SIDE_MARGIN: f32 = 14.0;

pub fn metrics(st: &State, bar_top: bool) -> Metrics {
    let strip = if bar_top { crate::layout::strip(st) } else { 0.0 };
    Metrics::new(st.cfg.bar.edge, strip)
}

/// Safe screen insets `(left, top, right, bottom)` keeping notifications clear of the bar.
pub fn insets(st: &State, edge_here: Edge, bar_here: bool) -> (f32, f32, f32, f32) {
    let far = |e: Edge| {
        if bar_here && edge_here == e {
            crate::layout::strip(st) + 10.0
        } else {
            SIDE_MARGIN
        }
    };
    (far(Edge::Left), far(Edge::Top), far(Edge::Right), far(Edge::Bottom))
}

pub fn pill_width(ni: &NotifIsland, sh: &Shared, ctx: Ctx, m: Metrics) -> f32 {
    let n = &ni.toast.note;
    let title = if n.title.is_empty() { &n.app } else { &n.title };
    let body = n.body.replace('\n', " · ");
    let title_w = sh.measure(title, 13.5, 600, None).0;
    let body_w = sh.measure(&body, 12.5, 400, None).0;
    // Reserve space for the subtle dismiss button + any inline action or file reveal button.
    let dismiss_w = 28.0;
    let action_w = super::note::extra(sh, &ni.toast).map_or(0.0, |e| e.3 + 10.0) + if matches!(ni.toast.to, To::File(_)) { 34.0 } else { 0.0 };
    m.pill_width(title_w.max(body_w) + 2.0 + dismiss_w + action_w, ctx.w)
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, seq: u64) -> (f32, f32) {
    let m = metrics(st, false);
    let Some(ni) = st.notif_islands.iter().find(|i| i.seq == seq) else {
        return (m.orb, m.orb);
    };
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
    let r = super::radius(st, &What::NotifIsland(seq), (a.w, a.h));
    let s = ui.spot(a, &label, r, act);
    s.alt = Act::IslandDismiss(seq);
    s.detail = tr("Notifications").into();

    let orb_morph = matches!(st.cfg.alerts.animation, smooth_core::config::NoteAnim::Spring | smooth_core::config::NoteAnim::Drop);
    if orb_morph && ni.phase.is_orb() {
        super::note::face(ui, &ni.toast, a);
        return;
    }

    let (rcx, rcy, rr) = m.ring_bounds();
    let icon_box = rect(rcx - rr, rcy - rr, rr * 2.0, rr * 2.0);
    super::note::face(ui, &ni.toast, icon_box);

    let mut right_edge = a.w - 12.0;
    let bx = right_edge - 26.0;
    ui.icon_button(rect(bx, ((a.h - 26.0) / 2.0).round(), 26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::IslandDismiss(seq));
    right_edge = bx - 4.0;

    if let Some((label, name, extra_act, w)) = super::note::extra(ui.p.shared(), &ni.toast) {
        let bx = right_edge - w;
        ui.button(rect(bx, ((a.h - 28.0) / 2.0).round(), w, 28.0), None, &label, Kind::Normal, extra_act).label = name.into();
        right_edge = bx - 8.0;
    }
    if let To::File(p) = &ni.toast.to {
        let bx = right_edge - 28.0;
        ui.icon_button(rect(bx, ((a.h - 28.0) / 2.0).round(), 28.0, 28.0), g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()));
        right_edge = bx - 6.0;
    }

    let tx = icon_box.right() + 13.0;
    let tw = (right_edge - tx).max(0.0);
    if tw > 8.0 {
        let title = if n.title.is_empty() { &n.app } else { &n.title };
        let body = n.body.replace('\n', " · ");
        if body.is_empty() {
            ui.text(title, rect(tx, 0.0, tw, a.h), 13.5, 600, c.text);
        } else {
            let top = ((a.h - 38.0) / 2.0).round();
            ui.text(title, rect(tx, top, tw, 20.0), 13.5, 600, c.text);
            ui.text(&body, rect(tx, top + 20.0, tw, 18.0), 12.5, 400, c.dim);
        }
    }
}

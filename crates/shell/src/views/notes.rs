//! Sticky Notes-inspired Quick Notes panel connected to Obsidian.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::edit::FormatAction;
use smooth_core::i18n::tr;
use smooth_core::notes::{extract_embeds, vault_name};
use smooth_core::{rect, Rect};

const W: f32 = 376.0;
const H: f32 = 468.0;
const PAD: f32 = 12.0;
const INNER: f32 = 16.0;
const HEAD: f32 = 40.0;
const SOURCE: f32 = 32.0;
const FOOT: f32 = 48.0;
const TITLE_H: f32 = 30.0;
const ROW: f32 = 70.0;
const THUMB_H: f32 = 148.0;
const THUMB_GAP: f32 = 10.0;
const BODY_SIZE: f32 = 13.5;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), H.min(ctx.h - 90.0))
}

fn banner_height(st: &State) -> f32 {
    match &st.notes_health {
        NotesHealth::Ready => 0.0,
        NotesHealth::Unconfigured => {
            if st.obsidian.vaults.is_empty() {
                78.0
            } else {
                108.0
            }
        }
        NotesHealth::Missing { .. } | NotesHealth::Error { .. } => 96.0,
    }
}

fn body_area(st: &State, full: Rect) -> Rect {
    let mut a = full.inset(PAD, 8.0);
    a.cut_top(HEAD + 2.0);
    let bh = banner_height(st);
    if bh > 0.0 {
        a.cut_top(bh + 6.0);
    }
    if !st.notes_list {
        if st.active_note().is_some_and(|n| !n.source.is_empty()) {
            a.cut_top(SOURCE + 4.0);
        }
        a.cut_bottom(FOOT + 4.0);
    }
    a.inset(INNER - PAD, 2.0)
}

fn editor_total_height(st: &State, sh: &Shared, area: Rect) -> f32 {
    let body_text = if st.field == Some(Field::NoteBody) { st.drafts.get(&Field::NoteBody).map_or_else(String::new, |t| t.display_text()) } else { st.draft(Field::NoteBody).to_string() };
    let text_h = if body_text.is_empty() { BODY_SIZE * 1.45 } else { sh.measure_multiline(&body_text, BODY_SIZE, 400, area.w) };
    let embeds = extract_embeds(st.draft(Field::NoteBody));
    let thumbs_h = if embeds.is_empty() { 0.0 } else { 12.0 + embeds.len() as f32 * (THUMB_H + THUMB_GAP) };
    (TITLE_H + 8.0 + text_h + 18.0 + thumbs_h).max(area.h)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let mut a = full.inset(PAD, 8.0);

    // Header bar: list toggle, new note, vault/title, ..., pin, close.
    let mut head = a.cut_top(HEAD);
    ui.icon_button(head.cut_left(32.0).center(30.0, 30.0), g::MENU, tr("All notes"), Act::NoteListToggle).tip = Some(tr("All notes").into());
    head.cut_left(2.0);
    ui.icon_button(head.cut_left(32.0).center(30.0, 30.0), g::ADD, tr("New note"), Act::NoteNew).tip = Some(tr("New note").into());
    ui.icon_button(head.cut_right(32.0).center(30.0, 30.0), g::CLOSE, tr("Close"), Act::Close).tip = Some(tr("Close").into());
    head.cut_right(2.0);
    let pin_rect = head.cut_right(32.0).center(30.0, 30.0);
    if st.notes_pinned {
        ui.p.fill(pin_rect, 15.0, c.accent.alpha(0.2));
        ui.p.icon(g::UNPIN, pin_rect, 14.0, c.accent);
        ui.spot(pin_rect, tr("Unpin"), 15.0, Act::NotePinToggle).tip = Some(tr("Unpin").into());
    } else {
        ui.icon_button(pin_rect, g::PIN, tr("Keep on top"), Act::NotePinToggle).tip = Some(tr("Keep on top").into());
    }
    head.cut_right(2.0);
    ui.icon_button(head.cut_right(32.0).center(30.0, 30.0), g::MORE, tr("More"), Act::Open(What::Menu(Menu::QuickNote))).tip = Some(tr("More").into());
    head.cut_left(6.0);
    head.cut_right(6.0);

    let title = if st.notes_list {
        tr("Notes").to_string()
    } else if !st.cfg.notes.vault.trim().is_empty() {
        vault_name(&st.cfg.notes.vault)
    } else {
        tr("Notes").to_string()
    };
    let dot_col = match &st.notes_health {
        NotesHealth::Ready => c.good,
        NotesHealth::Unconfigured => c.faint,
        NotesHealth::Missing { .. } | NotesHealth::Error { .. } => c.warn,
    };
    ui.p.circle(head.x + 5.0, head.cy(), 3.0, dot_col);
    head.cut_left(13.0);
    ui.text(&title, head, 13.0, 600, if st.notes_list { c.text } else { c.dim });

    ui.p.fill(rect(full.x + PAD, a.y, full.w - PAD * 2.0, 1.0), 0.0, c.line);
    a.cut_top(2.0);

    let bh = banner_height(st);
    if bh > 0.0 {
        banner(ui, a.cut_top(bh));
        a.cut_top(6.0);
    }

    if !st.notes_list {
        if let Some(n) = st.active_note().filter(|n| !n.source.is_empty()) {
            source_bar(ui, a.cut_top(SOURCE), &n.source, &n.source_id);
            a.cut_top(4.0);
        }
        let foot = a.cut_bottom(FOOT);
        ui.p.fill(rect(full.x + PAD, foot.y - 2.0, full.w - PAD * 2.0, 1.0), 0.0, c.line);
        toolbar(ui, foot);
        a.cut_bottom(4.0);
    }

    let area = body_area(st, full);
    if st.notes_list {
        let total = if st.quick_notes.is_empty() { area.h } else { st.quick_notes.len() as f32 * ROW + 48.0 };
        ui.out.body = Some((area, total));
    } else {
        let total = editor_total_height(st, ui.p.shared(), area);
        ui.out.body = Some((area, total));
    }
}

fn banner(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    match &st.notes_health {
        NotesHealth::Ready => {}
        NotesHealth::Unconfigured => {
            ui.p.fill(r, 14.0, c.card);
            let mut q = r.inset(12.0, 9.0);
            ui.text(tr("Connect an Obsidian vault"), q.cut_top(20.0), 12.5, 600, c.text);
            q.cut_top(5.0);
            if !st.obsidian.vaults.is_empty() {
                let mut row = q.cut_top(28.0);
                for v in st.obsidian.vaults.iter().take(2) {
                    let w = (ui.p.measure(&v.name, 12.0, 600) + 20.0).min(130.0);
                    if row.w >= w {
                        ui.button(row.cut_left(w), None, &v.name, Kind::Primary, Act::NotesSelectVault(v.path.clone()));
                        row.cut_left(6.0);
                    }
                }
                q.cut_top(6.0);
            }
            let mut btns = q.cut_top(28.0);
            ui.button(btns.cut_left(120.0), Some(g::FOLDER), tr("Choose folder"), Kind::Normal, Act::NotesChooseVault);
            btns.cut_left(6.0);
            ui.button(btns.cut_left(92.0), Some(g::SETTINGS), tr("Settings"), Kind::Quiet, Act::Open(What::Settings(Page::Notes)));
        }
        NotesHealth::Missing { path, detail } | NotesHealth::Error { path, detail } => {
            let tint = if matches!(st.notes_health, NotesHealth::Missing { .. }) { c.warn } else { c.bad };
            ui.p.fill(r, 14.0, tint.alpha(0.14));
            ui.p.stroke(r, 14.0, 1.0, tint.alpha(0.45));
            let mut q = r.inset(12.0, 9.0);
            ui.text(detail, q.cut_top(19.0), 12.5, 600, c.text);
            let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
            ui.text(name, q.cut_top(17.0), 11.5, 400, c.dim);
            q.cut_top(7.0);
            let mut btns = q.cut_top(30.0);
            ui.button(btns.cut_left(136.0), Some(g::ADD), tr("Create new file"), Kind::Primary, Act::NoteRecoverCreate);
            btns.cut_left(6.0);
            ui.button(btns.cut_left(86.0), None, tr("Refresh"), Kind::Normal, Act::NoteRefresh);
            btns.cut_left(6.0);
            ui.button(btns.cut_left(78.0), None, tr("Settings"), Kind::Quiet, Act::Open(What::Settings(Page::Notes)));
        }
    }
}

fn source_bar(ui: &mut Ui, mut r: Rect, source: &str, source_id: &str) {
    let c = ui.c;
    r.cut_left(INNER - PAD);
    let lbl = tr("Source:");
    let lw = ui.p.measure(lbl, 12.0, 400) + 6.0;
    ui.text(lbl, r.cut_left(lw), 12.0, 400, c.dim);
    let name_w = ui.p.measure(source, 12.0, 500).min(170.0);
    let icon_w = if source_id.is_empty() { 0.0 } else { 22.0 };
    let chip_w = 10.0 + icon_w + name_w + 26.0;
    let chip = r.cut_left(chip_w).center(chip_w, 26.0);
    ui.p.fill(chip, 13.0, c.track);
    let mut inner = chip.inset(8.0, 0.0);
    let close_r = inner.cut_right(18.0);
    if !source_id.is_empty() {
        ui.picture(&IconRef::App(source_id.to_string()), inner.cut_left(16.0).center(16.0, 16.0));
        inner.cut_left(6.0);
        let hit = rect(chip.x, chip.y, chip.w - 22.0, chip.h);
        ui.spot(hit, source, 13.0, Act::App(source_id.to_string())).tip = Some(tr("Open").into());
    }
    ui.text(source, inner, 12.0, 500, c.text);
    ui.p.icon(g::CLOSE, close_r, 9.5, c.dim);
    ui.spot(close_r.inset(-2.0, -4.0), tr("Remove source"), 10.0, Act::NoteClearSource).tip = Some(tr("Remove source").into());
}

fn toolbar(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    let mut row = r.inset(2.0, 6.0);
    let formats = [
        (g::BOLD, tr("Bold"), FormatAction::Bold),
        (g::ITALIC, tr("Italic"), FormatAction::Italic),
        (g::UNDERLINE, tr("Underline"), FormatAction::Underline),
        (g::STRIKE, tr("Strikethrough"), FormatAction::Strike),
        (g::LIST, tr("Bullet list"), FormatAction::Bullet),
    ];
    for (glyph, label, action) in formats {
        ui.icon_button(row.cut_left(30.0).center(28.0, 30.0), glyph, label, Act::NoteFormat(action)).tip = Some(label.into());
        row.cut_left(2.0);
    }
    row.cut_left(4.0);
    ui.p.fill(rect(row.x, row.cy() - 9.0, 1.0, 18.0), 0.0, c.line);
    row.cut_left(6.0);
    ui.icon_button(row.cut_left(30.0).center(28.0, 30.0), g::STASH, tr("Insert from clipboard"), Act::Open(What::Menu(Menu::NoteInsert))).tip = Some(tr("Insert from clipboard").into());

    let shot_label = tr("Screenshot");
    let shot_w = (ui.p.measure(shot_label, 12.5, 600) + 42.0).min(row.w.max(96.0));
    let shot_r = row.cut_right(shot_w).center(shot_w, 32.0);
    ui.p.fill(shot_r, 11.0, c.well);
    ui.p.stroke(shot_r, 11.0, 1.0, c.line);
    let mut inner = shot_r.center(shot_w - 22.0, shot_r.h);
    ui.p.icon(g::CAMERA, inner.cut_left(16.0), 14.0, c.text);
    inner.cut_left(6.0);
    ui.text(shot_label, inner, 12.5, 600, c.text);
    ui.spot(shot_r, shot_label, 11.0, Act::NoteScreenshot);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if st.notes_list {
        if st.quick_notes.is_empty() {
            ui.empty(rect(a.x, a.y, a.w, (a.h - 50.0).max(90.0)), g::NOTE, tr("No notes yet"), tr("Click + to write your first note"));
            ui.button(rect(a.cx() - 62.0, a.cy() + 26.0, 124.0, 32.0), Some(g::ADD), tr("New note"), Kind::Primary, Act::NoteNew);
            return;
        }
        let active_id = st.active_note.as_deref();
        for n in &st.quick_notes {
            let r = a.cut_top(ROW).inset(0.0, 3.0);
            let on = active_id == Some(n.id.as_str());
            ui.p.fill(r, 13.0, if on { c.accent.alpha(0.14) } else { c.card });
            if on {
                ui.p.stroke(r, 13.0, 1.0, c.accent.alpha(0.45));
            }
            let heading = n.heading();
            let shown_title = if heading.is_empty() { tr("Untitled note").to_string() } else { heading };
            ui.spot(r, &shown_title, 13.0, Act::NoteSelect(n.id.clone())).role = Role::Radio(on);
            let mut inner = r.inset(12.0, 8.0);
            ui.icon_button(inner.cut_right(26.0).center(24.0, 24.0), g::CLOSE, tr("Delete"), Act::NoteDelete(n.id.clone()));
            ui.text(&shown_title, inner.cut_top(19.0), 13.0, 600, c.text);
            let snippet = n.body.lines().map(str::trim).find(|l| !l.is_empty() && *l != shown_title).unwrap_or("");
            if !snippet.is_empty() {
                ui.text(snippet, inner.cut_top(16.0), 11.5, 400, c.dim);
            }
            let has_img = !extract_embeds(&n.body).is_empty();
            let mut meta = vec![];
            if !n.created.is_empty() {
                meta.push(n.created.as_str());
            }
            if !n.source.is_empty() {
                meta.push(n.source.as_str());
            }
            let meta_line = if has_img {
                if meta.is_empty() {
                    tr("Picture").to_string()
                } else {
                    format!("{} · {}", meta.join(" · "), tr("Picture"))
                }
            } else {
                meta.join(" · ")
            };
            ui.text(&meta_line, inner.cut_bottom(14.0), 11.0, 400, c.faint);
        }
        a.cut_top(6.0);
        let [open, refresh] = a.center(a.w.min(280.0), 30.0).columns(2, 8.0)[..] else { return };
        ui.button(open, None, tr("Open in Obsidian"), Kind::Quiet, Act::NoteOpenObsidian);
        ui.button(refresh, None, tr("Refresh"), Kind::Quiet, Act::NoteRefresh);
        return;
    }

    // Editor view.
    let title_r = a.cut_top(TITLE_H);
    let ts = ui.spot(title_r, tr("Title"), 8.0, Act::Field(Field::NoteTitle));
    ts.role = Role::Field;
    ts.glow = None;
    ui.edit_styled(title_r, Field::NoteTitle, tr("Title"), 15.5, 600);
    a.cut_top(8.0);

    let embeds = extract_embeds(st.draft(Field::NoteBody));
    let thumbs_reserved = if embeds.is_empty() { 0.0 } else { 12.0 + embeds.len() as f32 * (THUMB_H + THUMB_GAP) };
    let body_min_h = (a.h - thumbs_reserved).max(120.0);
    let body_slot = rect(a.x, a.y, a.w, body_min_h);
    let bs = ui.spot(body_slot, tr("Take a note…"), 8.0, Act::Field(Field::NoteBody));
    bs.role = Role::Field;
    bs.glow = None;
    let used = ui.multiline_edit(body_slot, Field::NoteBody, tr("Take a note…"), BODY_SIZE);
    let advance = used.max(if embeds.is_empty() { a.h } else { 48.0 });
    // Expand clickable body area when text exceeds initial slot height.
    if advance > body_min_h {
        let extra = ui.spot(rect(a.x, a.y, a.w, advance), tr("Take a note…"), 8.0, Act::Field(Field::NoteBody));
        extra.role = Role::Field;
        extra.glow = None;
    }
    a.cut_top(advance.min(a.h));

    if !embeds.is_empty() {
        a.cut_top(12.0);
        for name in embeds {
            let r = a.cut_top(THUMB_H);
            a.cut_top(THUMB_GAP);
            let resolved = st.note_resolve_image(&name).map(|p| p.to_string_lossy().into_owned());
            if let Some(ref p) = resolved {
                let s = ui.spot(r, &name, 12.0, Act::Edit(p.clone()));
                s.tip = Some(tr("Draw on it").into());
                s.glow = None;
            }
            let del = rect(r.right() - 28.0, r.y + 6.0, 22.0, 22.0);
            if ui.p.sees(r) {
                ui.p.fill(r, 12.0, c.well);
                match resolved.as_ref().and_then(|p| st.icon(&format!("preview:{p}"))) {
                    Some(b) => {
                        ui.p.image(&b, r, 12.0, 1.0);
                        ui.p.stroke(r, 12.0, 1.0, c.line);
                    }
                    None => {
                        ui.p.icon(g::PICTURE, r.center(28.0, 28.0), 22.0, c.faint);
                        ui.center(&name, rect(r.x + 8.0, r.bottom() - 28.0, r.w - 16.0, 18.0), 11.0, 400, c.dim);
                    }
                }
                ui.p.fill(del, 11.0, c.well.alpha(0.88));
                ui.p.icon(g::CLOSE, del, 10.0, c.text);
            }
            ui.spot(del, tr("Remove"), 11.0, Act::NoteRemoveEmbed(name)).tip = Some(tr("Remove").into());
        }
    }
}

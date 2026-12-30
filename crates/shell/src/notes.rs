//! Obsidian-connected Quick Notes controller.
use crate::app::{App, Tick};
use crate::jobs::{self, ObsidianInfo};
use crate::state::*;
use crate::views::topic;
use smooth_core::config::NoteMode;
use smooth_core::date;
use smooth_core::edit::{FormatAction, TextBox};
use smooth_core::i18n::tr;
use smooth_core::notes::{append_embed, note_filename, obsidian_uri, parse_note_block, parse_single_file, remove_embed, render_note_block, render_single_file, QuickNote};
use smooth_core::stash::StashKind;
use smooth_core::store::write_atomic;
use smooth_platform::util;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

fn now_display() -> String {
    let s = date::stamp(util::local_now());
    if s.len() >= 15 {
        format!("{} {}:{}", &s[..10], &s[11..13], &s[13..15])
    } else {
        s
    }
}

fn next_id(notes: &[QuickNote]) -> String {
    let max = notes.iter().filter_map(|n| n.id.strip_prefix('n')?.parse::<u64>().ok()).max().unwrap_or(0);
    format!("n{}", max + 1)
}

fn mtime(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}

fn unique_path(dir: &Path, desired_name: &str) -> PathBuf {
    let candidate = dir.join(desired_name);
    if !candidate.exists() {
        return candidate;
    }
    let p = Path::new(desired_name);
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "note".into());
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 2..1000 {
        let next = dir.join(format!("{stem} {n}{ext}"));
        if !next.exists() {
            return next;
        }
    }
    candidate
}

impl App {
    pub fn notes_scan(&mut self) {
        jobs::obsidian(&self.link, self.st.cfg.notes.vault.clone());
    }

    pub fn notes_on_scan(&mut self, mut info: ObsidianInfo) {
        if self.st.apps.iter().any(|a| a.name.to_lowercase().starts_with("obsidian")) {
            info.installed = true;
        }
        let changed = self.st.obsidian != info;
        self.st.obsidian = info;
        if changed {
            self.dirty |= topic::VIEW | topic::LISTS;
        }
    }

    pub fn notes_reset_target(&mut self) {
        self.st.notes_existed = false;
        self.st.notes_mtime = None;
        self.st.quick_notes.clear();
        self.st.active_note = None;
        self.unsaved.notes = false;
        self.notes_scan();
        self.notes_load(false);
    }

    pub fn notes_sync_drafts(&mut self) {
        let Some(id) = self.st.active_note.clone() else { return };
        let title = self.st.draft(Field::NoteTitle).to_string();
        let body = self.st.draft(Field::NoteBody).to_string();
        if let Some(n) = self.st.quick_notes.iter_mut().find(|n| n.id == id) {
            n.title = title;
            n.body = body;
        }
    }

    fn notes_load_drafts(&mut self) {
        let (title, body) = self.st.active_note().map(|n| (n.title.clone(), n.body.clone())).unwrap_or_default();
        self.st.drafts.insert(Field::NoteTitle, TextBox::new(&title));
        self.st.drafts.insert(Field::NoteBody, TextBox::new_multiline(&body));
    }

    fn notes_capture_source(&self) -> (String, String) {
        if !self.st.cfg.notes.track_source || self.before == 0 {
            return (String::new(), String::new());
        }
        let Some(id) = self.st.owner.get(&self.before) else {
            return (String::new(), String::new());
        };
        let name = self.st.app_name(id);
        if name.is_empty() || name.eq_ignore_ascii_case(smooth_core::APP) {
            return (String::new(), String::new());
        }
        (name, id.clone())
    }

    pub fn notes_load(&mut self, user_refresh: bool) {
        let vault_str = self.st.cfg.notes.vault.trim().to_string();
        if vault_str.is_empty() {
            self.st.notes_health = NotesHealth::Unconfigured;
            self.dirty |= topic::VIEW | topic::LISTS;
            return;
        }
        let vault = PathBuf::from(&vault_str);
        if !vault.is_dir() {
            self.st.notes_health = NotesHealth::Missing { path: vault_str, detail: tr("The Obsidian vault folder was moved or deleted").into() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return;
        }
        let Some(dir) = self.st.note_dir() else {
            self.st.notes_health = NotesHealth::Unconfigured;
            return;
        };
        match self.st.cfg.notes.mode {
            NoteMode::SingleFile => {
                let target = dir.join(&self.st.cfg.notes.file);
                if target.is_file() {
                    match std::fs::read_to_string(&target) {
                        Ok(text) => {
                            let prev_id = self.st.active_note.clone();
                            let prev_sources: std::collections::HashMap<_, _> = self.st.quick_notes.iter().filter(|n| !n.source_id.is_empty()).map(|n| (n.id.clone(), n.source_id.clone())).collect();
                            let mut notes = parse_single_file(&text);
                            for n in &mut notes {
                                if let Some(sid) = prev_sources.get(&n.id) {
                                    n.source_id = sid.clone();
                                }
                            }
                            self.st.notes_mtime = mtime(&target);
                            self.st.notes_existed = true;
                            self.st.notes_health = NotesHealth::Ready;
                            self.st.quick_notes = notes;
                            self.unsaved.notes = false;
                            let keep = prev_id.filter(|id| self.st.quick_notes.iter().any(|n| n.id == *id));
                            self.st.active_note = keep.or_else(|| self.st.quick_notes.first().map(|n| n.id.clone()));
                            if self.st.active_note.is_none() && !user_refresh {
                                self.notes_ensure_active(false);
                            }
                            self.notes_load_drafts();
                        }
                        Err(e) => {
                            self.st.notes_health = NotesHealth::Error { path: target.to_string_lossy().into_owned(), detail: e.to_string() };
                        }
                    }
                } else if self.st.notes_existed {
                    self.st.notes_health = NotesHealth::Missing { path: target.to_string_lossy().into_owned(), detail: tr("The note file was deleted or moved").into() };
                } else {
                    self.st.notes_mtime = None;
                    self.st.notes_health = NotesHealth::Ready;
                    if self.st.quick_notes.is_empty() && !user_refresh {
                        self.notes_ensure_active(false);
                    }
                    self.notes_load_drafts();
                }
            }
            NoteMode::PerNote => {
                if !dir.is_dir() {
                    if self.st.notes_existed {
                        self.st.notes_health = NotesHealth::Missing { path: dir.to_string_lossy().into_owned(), detail: tr("The notes folder was deleted or moved").into() };
                    } else {
                        self.st.notes_mtime = None;
                        self.st.notes_health = NotesHealth::Ready;
                        if self.st.quick_notes.is_empty() && !user_refresh {
                            self.notes_ensure_active(false);
                        }
                        self.notes_load_drafts();
                    }
                    self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
                    return;
                }
                let prev_id = self.st.active_note.clone();
                if self.st.notes_existed && self.unsaved.notes {
                    if let Some(missing) = prev_id.as_ref().and_then(|id| self.st.quick_notes.iter().find(|n| n.id == *id)?.file.clone()).filter(|p| !Path::new(p).exists()) {
                        self.st.notes_health = NotesHealth::Missing { path: missing, detail: tr("The note file was deleted or moved").into() };
                        self.dirty |= topic::VIEW | topic::LISTS;
                        return;
                    }
                }
                let prev_sources: std::collections::HashMap<_, _> = self.st.quick_notes.iter().filter(|n| !n.source_id.is_empty()).map(|n| (n.id.clone(), n.source_id.clone())).collect();
                let mut entries: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(&dir)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")))
                    .map(|p| (mtime(&p).unwrap_or(SystemTime::UNIX_EPOCH), p))
                    .collect();
                entries.sort_by_key(|e| std::cmp::Reverse(e.0));
                entries.truncate(200);
                let newest = entries.first().map(|e| e.0);
                let mut notes = Vec::with_capacity(entries.len());
                for (_, path) in entries {
                    let Ok(text) = std::fs::read_to_string(&path) else { continue };
                    let pstr = path.to_string_lossy().into_owned();
                    let mut n = parse_note_block(&text, pstr.clone());
                    n.file = Some(pstr.clone());
                    if let Some(sid) = prev_sources.get(&pstr) {
                        n.source_id = sid.clone();
                    }
                    notes.push(n);
                }
                self.st.notes_mtime = newest;
                self.st.notes_existed = self.st.notes_existed || !notes.is_empty();
                self.st.notes_health = NotesHealth::Ready;
                self.st.quick_notes = notes;
                self.unsaved.notes = false;
                let keep = prev_id.filter(|id| self.st.quick_notes.iter().any(|n| n.id == *id));
                self.st.active_note = keep.or_else(|| self.st.quick_notes.first().map(|n| n.id.clone()));
                if self.st.active_note.is_none() && !user_refresh {
                    self.notes_ensure_active(false);
                }
                self.notes_load_drafts();
            }
        }
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    pub fn notes_watch(&mut self) {
        let open = matches!(self.panel(), Some(What::Widget(smooth_core::config::Island::Notes))) || (self.panel() == Some(&What::Home) && self.st.tab == Tab::QuickNotes);
        if !open {
            return;
        }
        if matches!(self.st.notes_health, NotesHealth::Ready) {
            if let Some(path) = self.st.note_target_path() {
                match self.st.cfg.notes.mode {
                    NoteMode::SingleFile => {
                        if self.st.notes_existed && !path.exists() {
                            self.st.notes_health = NotesHealth::Missing { path: path.to_string_lossy().into_owned(), detail: tr("The note file was deleted or moved").into() };
                            self.dirty |= topic::VIEW | topic::LISTS;
                        } else if !self.unsaved.notes && path.is_file() {
                            let now = mtime(&path);
                            if now != self.st.notes_mtime {
                                self.notes_load(false);
                            }
                        }
                    }
                    NoteMode::PerNote => {
                        let dir = self.st.note_dir();
                        let active_file = self.st.active_note().and_then(|n| n.file.as_ref()).map(PathBuf::from);
                        if self.st.notes_existed && dir.as_ref().is_some_and(|d| !d.is_dir()) {
                            let missing = dir.unwrap().to_string_lossy().into_owned();
                            self.st.notes_health = NotesHealth::Missing { path: missing, detail: tr("The notes folder was deleted or moved").into() };
                            self.dirty |= topic::VIEW | topic::LISTS;
                        } else if let Some(af) = active_file.filter(|f| self.st.notes_existed && !f.exists()) {
                            self.st.notes_health = NotesHealth::Missing { path: af.to_string_lossy().into_owned(), detail: tr("The note file was deleted or moved").into() };
                            self.dirty |= topic::VIEW | topic::LISTS;
                        } else if !self.unsaved.notes {
                            let newest = dir
                                .and_then(|d| std::fs::read_dir(d).ok())
                                .into_iter()
                                .flatten()
                                .flatten()
                                .map(|e| e.path())
                                .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")))
                                .filter_map(|p| mtime(&p))
                                .max();
                            if newest != self.st.notes_mtime {
                                self.notes_load(false);
                            }
                        }
                    }
                }
            }
        }
        self.after(Tick::NotesWatch, 2000);
    }

    pub fn notes_save(&mut self) -> bool {
        self.notes_sync_drafts();
        if self.st.cfg.notes.vault.trim().is_empty() {
            self.st.notes_health = NotesHealth::Unconfigured;
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let Some(dir) = self.st.note_dir() else { return false };
        match self.st.cfg.notes.mode {
            NoteMode::SingleFile => {
                let target = dir.join(&self.st.cfg.notes.file);
                if self.st.notes_existed && !target.exists() {
                    self.st.notes_health = NotesHealth::Missing { path: target.to_string_lossy().into_owned(), detail: tr("The note file was deleted or moved").into() };
                    self.unsaved.notes = true;
                    self.dirty |= topic::VIEW | topic::LISTS;
                    return false;
                }
                if let Err(e) = std::fs::create_dir_all(&dir) {
                    self.st.notes_health = NotesHealth::Error { path: dir.to_string_lossy().into_owned(), detail: e.to_string() };
                    self.dirty |= topic::VIEW | topic::LISTS;
                    return false;
                }
                let content = render_single_file(&self.st.quick_notes);
                match write_atomic(&target, content.as_bytes()) {
                    Ok(()) => {
                        self.st.notes_mtime = mtime(&target);
                        self.st.notes_existed = true;
                        self.st.notes_health = NotesHealth::Ready;
                        self.unsaved.notes = false;
                        true
                    }
                    Err(e) => {
                        self.st.notes_health = NotesHealth::Error { path: target.to_string_lossy().into_owned(), detail: e.to_string() };
                        self.dirty |= topic::VIEW | topic::LISTS;
                        false
                    }
                }
            }
            NoteMode::PerNote => {
                let Some(id) = self.st.active_note.clone() else {
                    self.unsaved.notes = false;
                    return true;
                };
                let Some(idx) = self.st.quick_notes.iter().position(|n| n.id == id) else {
                    self.unsaved.notes = false;
                    return true;
                };
                let note = self.st.quick_notes[idx].clone();
                if note.file.is_none() && note.is_empty() {
                    self.unsaved.notes = false;
                    return true;
                }
                if let Some(ref f) = note.file {
                    if self.st.notes_existed && !Path::new(f).exists() {
                        self.st.notes_health = NotesHealth::Missing { path: f.clone(), detail: tr("The note file was deleted or moved").into() };
                        self.unsaved.notes = true;
                        self.dirty |= topic::VIEW | topic::LISTS;
                        return false;
                    }
                }
                if let Err(e) = std::fs::create_dir_all(&dir) {
                    self.st.notes_health = NotesHealth::Error { path: dir.to_string_lossy().into_owned(), detail: e.to_string() };
                    self.dirty |= topic::VIEW | topic::LISTS;
                    return false;
                }
                let target = match &note.file {
                    Some(f) => PathBuf::from(f),
                    None => unique_path(&dir, &note_filename(&note.title, &date::stamp(util::local_now()))),
                };
                let content = render_note_block(&note);
                let content = if content.is_empty() { String::new() } else { format!("{content}\n") };
                match write_atomic(&target, content.as_bytes()) {
                    Ok(()) => {
                        let pstr = target.to_string_lossy().into_owned();
                        self.st.quick_notes[idx].id = pstr.clone();
                        self.st.quick_notes[idx].file = Some(pstr.clone());
                        self.st.active_note = Some(pstr);
                        self.st.notes_mtime = mtime(&target);
                        self.st.notes_existed = true;
                        self.st.notes_health = NotesHealth::Ready;
                        self.unsaved.notes = false;
                        true
                    }
                    Err(e) => {
                        self.st.notes_health = NotesHealth::Error { path: target.to_string_lossy().into_owned(), detail: e.to_string() };
                        self.dirty |= topic::VIEW | topic::LISTS;
                        false
                    }
                }
            }
        }
    }

    pub fn notes_recover_create(&mut self) {
        self.notes_sync_drafts();
        if self.st.cfg.notes.vault.trim().is_empty() {
            self.st.notes_health = NotesHealth::Unconfigured;
            self.dirty |= topic::VIEW | topic::LISTS;
            return;
        }
        let Some(dir) = self.st.note_dir() else { return };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.st.notes_health = NotesHealth::Error { path: dir.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return;
        }
        let saved = match self.st.cfg.notes.mode {
            NoteMode::SingleFile => {
                let target = dir.join(&self.st.cfg.notes.file);
                let content = render_single_file(&self.st.quick_notes);
                match write_atomic(&target, content.as_bytes()) {
                    Ok(()) => {
                        self.st.notes_mtime = mtime(&target);
                        self.st.notes_existed = true;
                        self.st.notes_health = NotesHealth::Ready;
                        self.unsaved.notes = false;
                        true
                    }
                    Err(e) => {
                        self.st.notes_health = NotesHealth::Error { path: target.to_string_lossy().into_owned(), detail: e.to_string() };
                        false
                    }
                }
            }
            NoteMode::PerNote => {
                let id = self.st.active_note.clone();
                let idx = id.and_then(|id| self.st.quick_notes.iter().position(|n| n.id == id));
                let target = if let Some(i) = idx {
                    self.st.quick_notes[i].file.clone().map(PathBuf::from).unwrap_or_else(|| unique_path(&dir, &note_filename(&self.st.quick_notes[i].title, &date::stamp(util::local_now()))))
                } else {
                    unique_path(&dir, &note_filename("", &date::stamp(util::local_now())))
                };
                let content = idx.map(|i| render_note_block(&self.st.quick_notes[i])).unwrap_or_default();
                let content = if content.is_empty() { String::new() } else { format!("{content}\n") };
                match write_atomic(&target, content.as_bytes()) {
                    Ok(()) => {
                        let pstr = target.to_string_lossy().into_owned();
                        if let Some(i) = idx {
                            self.st.quick_notes[i].id = pstr.clone();
                            self.st.quick_notes[i].file = Some(pstr.clone());
                            self.st.active_note = Some(pstr);
                        }
                        self.st.notes_mtime = mtime(&target);
                        self.st.notes_existed = true;
                        self.st.notes_health = NotesHealth::Ready;
                        self.unsaved.notes = false;
                        true
                    }
                    Err(e) => {
                        self.st.notes_health = NotesHealth::Error { path: target.to_string_lossy().into_owned(), detail: e.to_string() };
                        false
                    }
                }
            }
        };
        if saved {
            self.notes_load(false);
        }
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    fn notes_ensure_active(&mut self, capture_source: bool) -> String {
        if let Some(id) = self.st.active_note.clone().filter(|id| self.st.quick_notes.iter().any(|n| n.id == *id)) {
            return id;
        }
        let id = next_id(&self.st.quick_notes);
        let (source, source_id) = if capture_source { self.notes_capture_source() } else { (String::new(), String::new()) };
        self.st.quick_notes.insert(0, QuickNote { id: id.clone(), file: None, title: String::new(), source, source_id, created: now_display(), body: String::new() });
        self.st.active_note = Some(id.clone());
        id
    }

    pub fn notes_new(&mut self) {
        if self.unsaved.notes && matches!(self.st.notes_health, NotesHealth::Ready) {
            self.notes_save();
        }
        let id = next_id(&self.st.quick_notes);
        let (source, source_id) = self.notes_capture_source();
        self.st.quick_notes.insert(0, QuickNote { id: id.clone(), file: None, title: String::new(), source, source_id, created: now_display(), body: String::new() });
        self.st.active_note = Some(id);
        self.st.notes_list = false;
        self.notes_load_drafts();
        self.set_field(Some(Field::NoteTitle));
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    pub fn notes_select(&mut self, id: String) {
        if self.unsaved.notes && matches!(self.st.notes_health, NotesHealth::Ready) {
            self.notes_save();
        }
        if self.st.quick_notes.iter().any(|n| n.id == id) {
            self.st.active_note = Some(id);
            self.st.notes_list = false;
            self.notes_load_drafts();
            self.set_field(Some(Field::NoteBody));
            self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
        }
    }

    pub fn notes_delete(&mut self, id: String) {
        let Some(pos) = self.st.quick_notes.iter().position(|n| n.id == id) else { return };
        let removed = self.st.quick_notes.remove(pos);
        if self.st.cfg.notes.mode == NoteMode::PerNote {
            if let Some(f) = removed.file {
                let _ = std::fs::remove_file(f);
            }
        } else if matches!(self.st.notes_health, NotesHealth::Ready) {
            self.unsaved.notes = true;
            self.notes_save();
        }
        if self.st.active_note.as_deref() == Some(id.as_str()) {
            self.st.active_note = self.st.quick_notes.get(pos.min(self.st.quick_notes.len().saturating_sub(1))).map(|n| n.id.clone());
            if self.st.active_note.is_none() {
                self.notes_ensure_active(false);
            }
            self.notes_load_drafts();
        }
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    pub fn notes_clear_source(&mut self) {
        if let Some(id) = self.st.active_note.clone() {
            if let Some(n) = self.st.quick_notes.iter_mut().find(|n| n.id == id) {
                n.source.clear();
                n.source_id.clear();
                self.unsaved.notes = true;
                self.after(Tick::Save, 600);
                self.dirty |= topic::VIEW | topic::LISTS;
            }
        }
    }

    pub fn notes_format(&mut self, action: FormatAction) {
        self.notes_ensure_active(true);
        let tb = self.st.drafts.entry(Field::NoteBody).or_insert_with(|| TextBox::new_multiline(""));
        tb.multiline = true;
        tb.apply_format(action);
        self.set_field(Some(Field::NoteBody));
        self.notes_sync_drafts();
        self.unsaved.notes = true;
        self.after(Tick::Save, 600);
        self.dirty |= topic::EDIT | topic::LISTS;
    }

    pub fn notes_quick_add(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.unsaved.notes && matches!(self.st.notes_health, NotesHealth::Ready) {
            self.notes_save();
        }
        let id = next_id(&self.st.quick_notes);
        let (source, source_id) = self.notes_capture_source();
        self.st.quick_notes.insert(0, QuickNote { id: id.clone(), file: None, title: String::new(), source, source_id, created: now_display(), body: trimmed.to_string() });
        self.st.active_note = Some(id);
        self.st.notes_list = false;
        self.notes_load_drafts();
        self.unsaved.notes = true;
        self.notes_save();
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    pub fn notes_attach_image_path(&mut self, src_path: &str) -> bool {
        let src = Path::new(src_path);
        if !src.is_file() {
            return false;
        }
        let Some(attach_dir) = self.st.note_attachment_dir() else { return false };
        if let Err(e) = std::fs::create_dir_all(&attach_dir) {
            self.st.notes_health = NotesHealth::Error { path: attach_dir.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let filename = if src.parent() == Some(attach_dir.as_path()) {
            src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
        } else {
            let desired = src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| format!("Screenshot {}.png", date::stamp(util::local_now())));
            let dest = unique_path(&attach_dir, &desired);
            let bytes = match smooth_platform::vault::read(src) {
                Ok(b) => b,
                Err(e) => {
                    self.st.notes_health = NotesHealth::Error { path: src.to_string_lossy().into_owned(), detail: e.to_string() };
                    self.dirty |= topic::VIEW | topic::LISTS;
                    return false;
                }
            };
            if let Err(e) = write_atomic(&dest, &bytes) {
                self.st.notes_health = NotesHealth::Error { path: dest.to_string_lossy().into_owned(), detail: e.to_string() };
                self.dirty |= topic::VIEW | topic::LISTS;
                return false;
            }
            dest.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
        };
        if filename.is_empty() {
            return false;
        }
        self.notes_append_embed_name(&filename)
    }

    pub fn notes_attach_png_bytes(&mut self, bytes: &[u8]) -> bool {
        let Some(attach_dir) = self.st.note_attachment_dir() else { return false };
        if let Err(e) = std::fs::create_dir_all(&attach_dir) {
            self.st.notes_health = NotesHealth::Error { path: attach_dir.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let dest = unique_path(&attach_dir, &format!("Screenshot {}.png", date::stamp(util::local_now())));
        if let Err(e) = write_atomic(&dest, bytes) {
            self.st.notes_health = NotesHealth::Error { path: dest.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let filename = dest.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.notes_append_embed_name(&filename)
    }

    pub fn notes_attach_pixels(&mut self, p: &smooth_platform::image::Pixels) -> bool {
        let Some(attach_dir) = self.st.note_attachment_dir() else { return false };
        if let Err(e) = std::fs::create_dir_all(&attach_dir) {
            self.st.notes_health = NotesHealth::Error { path: attach_dir.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let dest = unique_path(&attach_dir, &format!("Screenshot {}.png", date::stamp(util::local_now())));
        if let Err(e) = smooth_platform::image::save_png(&dest, p) {
            self.st.notes_health = NotesHealth::Error { path: dest.to_string_lossy().into_owned(), detail: e.to_string() };
            self.dirty |= topic::VIEW | topic::LISTS;
            return false;
        }
        let filename = dest.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.notes_append_embed_name(&filename)
    }

    fn notes_append_embed_name(&mut self, filename: &str) -> bool {
        let id = self.notes_ensure_active(true);
        let current_body = self.st.draft(Field::NoteBody).to_string();
        let updated = append_embed(&current_body, filename);
        self.st.drafts.insert(Field::NoteBody, TextBox::new_multiline(&updated));
        if let Some(n) = self.st.quick_notes.iter_mut().find(|n| n.id == id) {
            n.body = updated;
        }
        self.st.notes_list = false;
        self.unsaved.notes = true;
        let ok = self.notes_save();
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
        ok
    }

    pub fn notes_remove_embed(&mut self, filename: &str) {
        self.notes_sync_drafts();
        let Some(id) = self.st.active_note.clone() else { return };
        let current_body = self.st.draft(Field::NoteBody).to_string();
        let updated = remove_embed(&current_body, filename);
        self.st.drafts.insert(Field::NoteBody, TextBox::new_multiline(&updated));
        if let Some(n) = self.st.quick_notes.iter_mut().find(|n| n.id == id) {
            n.body = updated;
        }
        self.unsaved.notes = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    fn notes_insert_text(&mut self, text: &str, at_caret: bool) {
        let id = self.notes_ensure_active(true);
        let updated = if at_caret {
            let tb = self.st.drafts.entry(Field::NoteBody).or_insert_with(|| TextBox::new_multiline(""));
            tb.multiline = true;
            tb.insert(text);
            tb.text.clone()
        } else {
            let cur = self.st.draft(Field::NoteBody).to_string();
            let next = if cur.trim().is_empty() { text.to_string() } else { format!("{}\n{text}", cur.trim_end()) };
            self.st.drafts.insert(Field::NoteBody, TextBox::new_multiline(&next));
            next
        };
        if let Some(n) = self.st.quick_notes.iter_mut().find(|n| n.id == id) {
            n.body = updated;
        }
        self.st.notes_list = false;
        self.unsaved.notes = true;
        self.notes_save();
    }

    pub fn notes_from_stash(&mut self, stash_id: u64, open_panel: bool) {
        let Some(item) = self.st.stash.get(stash_id).cloned() else { return };
        if self.st.cfg.notes.vault.trim().is_empty() {
            self.st.notes_health = NotesHealth::Unconfigured;
            self.open(What::Widget(smooth_core::config::Island::Notes), None, None);
            self.say(tr("Notes"), tr("Choose an Obsidian vault first"));
            return;
        }
        if !self.unsaved.notes {
            self.notes_load(false);
        }
        let at_caret = !open_panel;
        match item.kind {
            StashKind::Image(path) => {
                self.notes_attach_image_path(&path);
            }
            StashKind::Text(t) | StashKind::Code { code: t, .. } => {
                self.notes_insert_text(&t, at_caret);
            }
            StashKind::Files(files) => {
                let mut text_lines = vec![];
                for f in files {
                    let low = f.to_ascii_lowercase();
                    if [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"].iter().any(|ext| low.ends_with(ext)) {
                        self.notes_attach_image_path(&f);
                    } else {
                        text_lines.push(f);
                    }
                }
                if !text_lines.is_empty() {
                    self.notes_insert_text(&text_lines.join("\n"), at_caret);
                }
            }
        }
        if open_panel {
            self.open(What::Widget(smooth_core::config::Island::Notes), None, None);
        }
        self.dirty |= topic::VIEW | topic::LISTS | topic::EDIT;
    }

    pub fn notes_screenshot(&mut self) {
        self.note_awaiting_shot = Some(Instant::now());
        self.expect();
        self.close(false);
        util::thread("open", || {
            std::thread::sleep(Duration::from_millis(350));
            util::open("ms-screenclip:");
        });
    }

    pub fn notes_take_awaited_shot(&mut self, path: &str) -> bool {
        let waiting = self.note_awaiting_shot.is_some_and(|t| t.elapsed() < Duration::from_secs(60));
        if !waiting {
            return false;
        }
        self.note_awaiting_shot = None;
        if !self.st.cfg.notes.vault.trim().is_empty() {
            if !self.unsaved.notes {
                self.notes_load(false);
            }
            self.notes_attach_image_path(path);
        }
        self.open(What::Widget(smooth_core::config::Island::Notes), Some(self.here()), None);
        true
    }

    pub fn notes_open_obsidian(&mut self) {
        let Some(target) = self.st.note_target_path() else {
            self.say(tr("Notes"), tr("Choose an Obsidian vault first"));
            return;
        };
        let path_str = target.to_string_lossy().into_owned();
        let uri = if self.st.obsidian.installed { obsidian_uri(&path_str) } else { path_str };
        self.expect();
        util::thread("open", move || {
            util::open(&uri);
        });
    }

    pub fn notes_copy_markdown(&mut self) {
        self.notes_sync_drafts();
        if let Some(n) = self.st.active_note() {
            let md = render_note_block(n);
            if self.copy(&md) {
                self.say(tr("Copied"), "");
            }
        }
    }
}

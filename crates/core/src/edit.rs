//! A single-line text field without the drawing. Positions count characters, not bytes.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preedit {
    /// Text being composed by an input method, shown inline at the caret.
    pub text: String,
    /// Caret position inside `text`, in characters.
    pub cursor: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBox {
    pub text: String,
    pub caret: usize,
    /// The other end of the selection.
    pub anchor: usize,
    /// Active input-method composition, not yet committed to `text`.
    pub preedit: Option<Preedit>,
    /// Allow line breaks and longer text for multi-line note editing.
    pub multiline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    Start,
    End,
    LineStart,
    LineEnd,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatAction {
    Bold,
    Italic,
    Underline,
    Strike,
    Bullet,
}

/// An accent written behind its letter, as some keyboards do it, a short vowel of Arabic, or the sign without any width that
/// keeps two Persian letters apart.
fn is_accent(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{200c}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{fe20}'..='\u{fe2f}')
}
/// Do the characters before and after position `i` make one sign? An emoji can be several: ❤️ is a heart and a wish for
/// colour, 👍🏽 a thumb and a skin, 👨‍👩‍👧 three people with joiners in between, and a flag two letters.
fn joined(c: &[char], i: usize) -> bool {
    if i == 0 || i >= c.len() {
        return false;
    }
    let picture = |c: char| matches!(c, '\u{2190}'..='\u{2bff}' | '\u{1f000}'..='\u{1faff}');
    let flag = |c: &char| matches!(c, '\u{1f1e6}'..='\u{1f1ff}');
    match c[i] {
        // The joiner, a wish for colour or none, the frame of a key, the skin, and the region of a flag such as Scotland's.
        '\u{200d}' | '\u{fe00}'..='\u{fe0f}' | '\u{20d0}'..='\u{20ff}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}' => true,
        n if is_accent(n) => true,
        n if c[i - 1] == '\u{200d}' => picture(n),
        // Several flags in a row are told apart by counting from the first.
        n => flag(&n) && c[..i].iter().rev().take_while(|c| flag(c)).count() % 2 == 1,
    }
}

impl TextBox {
    pub fn new(text: &str) -> Self {
        let n = text.chars().count();
        Self { text: text.into(), caret: n, anchor: n, preedit: None, multiline: false }
    }
    pub fn new_multiline(text: &str) -> Self {
        let clean = Self::clean_multiline(text);
        let n = clean.chars().count();
        Self { text: clean, caret: n, anchor: n, preedit: None, multiline: true }
    }
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn composing(&self) -> bool {
        self.preedit.as_ref().is_some_and(|p| !p.text.is_empty())
    }
    pub fn set(&mut self, text: &str) {
        if self.multiline {
            *self = Self::new_multiline(text);
        } else {
            *self = Self::new(text);
        }
    }
    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }
    pub fn selected(&self) -> String {
        let (a, b) = self.selection();
        self.text.chars().skip(a).take(b - a).collect()
    }
    /// The text before a position, for measuring.
    pub fn before(&self, at: usize) -> String {
        self.text.chars().take(at).collect()
    }
    /// Text as it should be drawn, with any active composition at the caret or in place of the selection.
    pub fn display_text(&self) -> String {
        let Some(p) = self.preedit.as_ref().filter(|p| !p.text.is_empty()) else {
            return self.text.clone();
        };
        let (a, b) = self.selection();
        let tail: String = self.text.chars().skip(b).collect();
        self.before(a) + &p.text + &tail
    }
    /// Caret position inside `display_text()`, in characters.
    pub fn display_caret(&self) -> usize {
        match self.preedit.as_ref().filter(|p| !p.text.is_empty()) {
            Some(p) => self.selection().0 + p.cursor.min(p.text.chars().count()),
            None => self.caret,
        }
    }
    /// Character range of the active composition inside `display_text()`.
    pub fn preedit_range(&self) -> Option<(usize, usize)> {
        let p = self.preedit.as_ref().filter(|p| !p.text.is_empty())?;
        let a = self.selection().0;
        Some((a, a + p.text.chars().count()))
    }
    fn clean_line(s: &str) -> String {
        s.trim_end_matches(['\r', '\n']).replace("\r\n", " ").chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
    }
    fn clean_multiline(s: &str) -> String {
        let normalized = s.replace("\r\n", "\n").replace('\r', "\n");
        let mut out = String::with_capacity(normalized.len());
        for c in normalized.chars() {
            if c == '\t' {
                out.push_str("  ");
            } else if c == '\n' || !c.is_control() {
                out.push(c);
            }
        }
        out
    }
    /// Update the inline input-method composition. An empty string clears it. A selection is only covered by it:
    /// it goes when the text is committed, and is back when the composition is cancelled.
    pub fn set_preedit(&mut self, s: &str, cursor: usize) {
        let clean = Self::clean_line(s);
        if clean.is_empty() {
            self.preedit = None;
            return;
        }
        let n = clean.chars().count();
        self.preedit = Some(Preedit { text: clean, cursor: cursor.min(n) });
    }
    /// Commit composed text from an input method and end the composition.
    pub fn commit_preedit(&mut self, s: &str) {
        self.preedit = None;
        if !s.is_empty() {
            self.insert(s);
        }
    }
    pub fn end_preedit(&mut self) {
        self.preedit = None;
    }
    fn replace(&mut self, a: usize, b: usize, with: &str) {
        let tail: String = self.text.chars().skip(b).collect();
        self.text = self.before(a) + with + &tail;
        self.caret = a + with.chars().count();
        self.anchor = self.caret;
        self.preedit = None;
    }
    pub fn insert(&mut self, s: &str) {
        let (clean, most) = if self.multiline { (Self::clean_multiline(s), 32_000usize) } else { (Self::clean_line(s), 2000usize) };
        let (a, b) = self.selection();
        // Nothing that is typed here is longer; a whole log pasted by mistake is.
        let clean: String = clean.chars().take(most.saturating_sub(self.len() - (b - a))).collect();
        self.replace(a, b, &clean);
    }
    /// Insert a newline in multiline mode, continuing or exiting `- ` bullet lists.
    pub fn insert_newline(&mut self) {
        if !self.multiline {
            return;
        }
        let (a, b) = self.selection();
        if a != b {
            self.replace(a, b, "\n");
            return;
        }
        let c: Vec<char> = self.text.chars().collect();
        let line_start = c[..self.caret].iter().rposition(|ch| *ch == '\n').map_or(0, |i| i + 1);
        let prefix: String = c[line_start..self.caret].iter().collect();
        if prefix == "- " {
            self.replace(line_start, self.caret, "");
        } else if prefix.starts_with("- ") {
            self.replace(self.caret, self.caret, "\n- ");
        } else {
            self.replace(self.caret, self.caret, "\n");
        }
    }
    /// Toggle Markdown inline formatting or bullet prefixes around the selection/caret.
    pub fn apply_format(&mut self, action: FormatAction) {
        let (open, close) = match action {
            FormatAction::Bold => ("**", "**"),
            FormatAction::Italic => ("*", "*"),
            FormatAction::Underline => ("<u>", "</u>"),
            FormatAction::Strike => ("~~", "~~"),
            FormatAction::Bullet => return self.toggle_bullets(),
        };
        let (a, b) = self.selection();
        let c: Vec<char> = self.text.chars().collect();
        let open_chars: Vec<char> = open.chars().collect();
        let close_chars: Vec<char> = close.chars().collect();
        let ol = open_chars.len();
        let cl = close_chars.len();
        if a != b {
            // Check if already wrapped inside the selection or immediately around it.
            let inner: String = c[a..b].iter().collect();
            if inner.len() >= open.len() + close.len() && inner.starts_with(open) && inner.ends_with(close) {
                let unwrapped = &inner[open.len()..inner.len() - close.len()];
                let new_len = unwrapped.chars().count();
                self.replace(a, b, unwrapped);
                self.anchor = a;
                self.caret = a + new_len;
            } else if a >= ol && b + cl <= c.len() && c[a - ol..a] == open_chars[..] && c[b..b + cl] == close_chars[..] {
                self.replace(b, b + cl, "");
                self.replace(a - ol, a, "");
                self.anchor = a - ol;
                self.caret = b - ol;
            } else {
                let wrapped = format!("{open}{inner}{close}");
                self.replace(a, b, &wrapped);
                self.anchor = a + ol;
                self.caret = b + ol;
            }
        } else {
            let markers = format!("{open}{close}");
            self.replace(a, a, &markers);
            self.caret = a + ol;
            self.anchor = self.caret;
        }
    }
    fn toggle_bullets(&mut self) {
        let (a, b) = self.selection();
        let c: Vec<char> = self.text.chars().collect();
        let start = c[..a].iter().rposition(|ch| *ch == '\n').map_or(0, |i| i + 1);
        let end = c[b..].iter().position(|ch| *ch == '\n').map_or(c.len(), |i| b + i);
        let slice: String = c[start..end].iter().collect();
        let lines: Vec<&str> = slice.split('\n').collect();
        let all_bulleted = lines.iter().filter(|l| !l.is_empty()).all(|l| l.starts_with("- ")) && lines.iter().any(|l| !l.is_empty());
        let mut updated = Vec::with_capacity(lines.len());
        let mut first_delta: isize = 0;
        let mut total_delta: isize = 0;
        for (idx, line) in lines.iter().enumerate() {
            if all_bulleted {
                if let Some(rest) = line.strip_prefix("- ") {
                    updated.push(rest.to_string());
                    if idx == 0 {
                        first_delta = -2;
                    }
                    total_delta -= 2;
                } else {
                    updated.push((*line).to_string());
                }
            } else if !line.starts_with("- ") && (!line.is_empty() || lines.len() == 1) {
                updated.push(format!("- {line}"));
                if idx == 0 {
                    first_delta = 2;
                }
                total_delta += 2;
            } else {
                updated.push((*line).to_string());
            }
        }
        let replacement = updated.join("\n");
        let new_a = if a == start && first_delta > 0 { a + first_delta as usize } else { (a as isize + first_delta).max(start as isize) as usize };
        let new_b = (b as isize + total_delta).max(new_a as isize) as usize;
        self.replace(start, end, &replacement);
        let max_len = self.len();
        self.anchor = new_a.min(max_len);
        self.caret = new_b.min(max_len);
    }
    fn to(&self, m: Move) -> usize {
        let c: Vec<char> = self.text.chars().collect();
        let mut i = self.caret;
        match m {
            Move::Left => (0..i).rev().find(|&i| !joined(&c, i)).unwrap_or(0),
            Move::Right => (i + 1..c.len()).find(|&i| !joined(&c, i)).unwrap_or(c.len()),
            Move::Start => 0,
            Move::End => c.len(),
            Move::LineStart => c[..i].iter().rposition(|ch| *ch == '\n').map_or(0, |p| p + 1),
            Move::LineEnd => c[i..].iter().position(|ch| *ch == '\n').map_or(c.len(), |p| i + p),
            Move::Up => {
                let line_start = c[..i].iter().rposition(|ch| *ch == '\n').map_or(0, |p| p + 1);
                if line_start == 0 {
                    return 0;
                }
                let col = i - line_start;
                let prev_end = line_start - 1;
                let prev_start = c[..prev_end].iter().rposition(|ch| *ch == '\n').map_or(0, |p| p + 1);
                (prev_start + col).min(prev_end)
            }
            Move::Down => {
                let line_start = c[..i].iter().rposition(|ch| *ch == '\n').map_or(0, |p| p + 1);
                let Some(rel_end) = c[i..].iter().position(|ch| *ch == '\n') else {
                    return c.len();
                };
                let col = i - line_start;
                let next_start = i + rel_end + 1;
                let next_end = c[next_start..].iter().position(|ch| *ch == '\n').map_or(c.len(), |p| next_start + p);
                (next_start + col).min(next_end)
            }
            Move::WordLeft => {
                while i > 0 && c[i - 1].is_whitespace() {
                    i -= 1;
                }
                while i > 0 && !c[i - 1].is_whitespace() {
                    i -= 1;
                }
                i
            }
            Move::WordRight => {
                while i < c.len() && !c[i].is_whitespace() {
                    i += 1;
                }
                while i < c.len() && c[i].is_whitespace() {
                    i += 1;
                }
                i
            }
        }
    }
    pub fn go(&mut self, m: Move, select: bool) {
        self.preedit = None;
        let (a, b) = self.selection();
        self.caret = match m {
            // Arrow keys drop a selection at its edge.
            Move::Left if !select && a != b => a,
            Move::Right if !select && a != b => b,
            _ => self.to(m),
        };
        if !select {
            self.anchor = self.caret;
        }
    }
    pub fn place(&mut self, at: usize, select: bool) {
        self.preedit = None;
        self.caret = at.min(self.len());
        if !select {
            self.anchor = self.caret;
        }
    }
    pub fn select_all(&mut self) {
        self.preedit = None;
        (self.anchor, self.caret) = (0, self.len());
    }
    /// Delete the selection, or what `m` jumps over.
    pub fn delete(&mut self, m: Move) {
        self.preedit = None;
        let (a, b) = self.selection();
        if a != b {
            return self.replace(a, b, "");
        }
        let t = match m {
            // An accent goes before its letter does, so that it can be corrected.
            Move::Left if self.text.chars().nth(self.caret.wrapping_sub(1)).is_some_and(is_accent) => self.caret - 1,
            _ => self.to(m),
        };
        self.replace(t.min(self.caret), t.max(self.caret), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typing_and_deleting_polish() {
        let mut t = TextBox::default();
        for s in ["ż", "ó", "ł", "w", "\n"] {
            t.insert(s);
        }
        assert_eq!((t.text.as_str(), t.caret), ("żółw", 4));
        t.delete(Move::Left);
        t.go(Move::Start, false);
        t.delete(Move::Right);
        assert_eq!((t.text.as_str(), t.caret), ("ół", 0));
    }
    #[test]
    fn selections() {
        let mut t = TextBox::new("one two three");
        t.go(Move::WordLeft, true);
        assert_eq!(t.selected(), "three");
        t.insert("3");
        assert_eq!(t.text, "one two 3");
        t.select_all();
        t.go(Move::Left, false);
        assert_eq!((t.caret, t.selected().as_str()), (0, ""));
        t.go(Move::WordRight, false);
        assert_eq!(t.caret, 4);
        t.delete(Move::WordRight);
        assert_eq!(t.text, "one 3");
        t.insert("a\r\nb");
        assert_eq!(t.text, "one a b3");
    }
    #[test]
    fn an_emoji_is_one_sign() {
        for sign in ["❤️", "👍🏽", "👨‍👩‍👧", "🏳️‍🌈", "🇧🇩", "1️⃣", "🏴󠁧󠁢󠁳󠁣󠁴󠁿", "😀"] {
            let n = sign.chars().count();
            let mut t = TextBox::new(&format!("a{sign}b"));
            t.go(Move::Left, false);
            t.go(Move::Left, false);
            assert_eq!(t.caret, 1, "{sign}");
            t.go(Move::Right, true);
            assert_eq!((t.caret, t.selected().as_str()), (1 + n, sign));
            t.place(1 + n, false);
            t.delete(Move::Left);
            assert_eq!((t.text.as_str(), t.caret), ("ab", 1), "{sign}");
            t.insert(sign);
            t.place(1, false);
            t.delete(Move::Right);
            assert_eq!((t.text.as_str(), t.caret), ("ab", 1), "{sign}");
        }
    }
    #[test]
    fn signs_next_to_each_other_stay_apart() {
        for (text, left) in [("🇧🇩🇵🇱", "🇧🇩"), ("🇧🇩🇵🇱🇩🇪", "🇧🇩🇵🇱"), ("👍🏽👍🏽", "👍🏽"), ("👍❤️", "👍"), ("11", "1"), ("a🇧🇩", "a")]
        {
            let mut t = TextBox::new(text);
            t.delete(Move::Left);
            assert_eq!(t.text, left, "{text}");
        }
        // The same joiner is an ordinary part of words in some languages.
        let mut t = TextBox::new("क्\u{200d}ष");
        t.delete(Move::Left);
        assert_eq!(t.text, "क्\u{200d}");
    }
    #[test]
    fn accents_behind_their_letter() {
        let mut t = TextBox::new("cafe\u{301}s");
        t.go(Move::Left, false);
        t.go(Move::Left, false);
        assert_eq!(t.caret, 3);
        t.go(Move::Right, false);
        assert_eq!(t.caret, 5);
        t.delete(Move::Left);
        assert_eq!((t.text.as_str(), t.caret), ("cafes", 4));
        t.place(0, false);
        t.delete(Move::Left);
        assert_eq!((t.text.as_str(), t.caret), ("cafes", 0));
        // A Persian word with the sign between two of its letters.
        let mut t = TextBox::new("می\u{200c}روم");
        t.place(1, false);
        t.go(Move::Right, false);
        assert_eq!(t.caret, 3, "it is passed with the letter in front of it");
        t.delete(Move::Left);
        assert_eq!(t.text, "میروم");
    }
    #[test]
    fn ime_composition_and_commit() {
        let mut t = TextBox::new("明天看牙");
        t.place(2, false);
        t.set_preedit("xia'wu", 6);
        assert!(t.composing());
        assert_eq!(t.text, "明天看牙");
        assert_eq!(t.display_text(), "明天xia'wu看牙");
        assert_eq!(t.display_caret(), 8);
        assert_eq!(t.preedit_range(), Some((2, 8)));

        t.commit_preedit("下午");
        assert!(!t.composing());
        assert_eq!(t.text, "明天下午看牙");
        assert_eq!(t.display_text(), "明天下午看牙");
        assert_eq!(t.caret, 4);
        assert_eq!(t.preedit_range(), None);
    }
    #[test]
    fn ime_replaces_selection_only_on_commit() {
        let mut t = TextBox::new("hello world");
        t.go(Move::WordLeft, true);
        t.set_preedit("shi'jie", 3);
        assert_eq!(t.display_text(), "hello shi'jie");
        assert_eq!(t.display_caret(), 9);
        assert_eq!(t.preedit_range(), Some((6, 13)));
        // Nothing is lost until something is there to replace it.
        t.end_preedit();
        assert!(!t.composing());
        assert_eq!((t.display_text().as_str(), t.selected().as_str()), ("hello world", "world"));
        t.set_preedit("", 0);
        assert!(!t.composing());
        t.set_preedit("shi'jie", 7);
        t.commit_preedit("世界");
        assert_eq!((t.text.as_str(), t.caret, t.selected().as_str()), ("hello 世界", 8, ""));
    }
    #[test]
    fn multiline_insert_and_bullets() {
        let mut t = TextBox::new_multiline("a\r\nb\rc\td");
        assert_eq!(t.text, "a\nb\nc  d");
        t.insert_newline();
        assert_eq!(t.text, "a\nb\nc  d\n");
        t.apply_format(FormatAction::Bullet);
        assert_eq!(t.text, "a\nb\nc  d\n- ");
        t.insert("item 1");
        t.insert_newline();
        assert_eq!(t.text, "a\nb\nc  d\n- item 1\n- ");
        t.insert_newline();
        assert_eq!(t.text, "a\nb\nc  d\n- item 1\n");
    }
    #[test]
    fn format_toggles_and_line_moves() {
        let mut t = TextBox::new_multiline("hello world\nsecond");
        t.anchor = 6;
        t.caret = 11;
        t.apply_format(FormatAction::Bold);
        assert_eq!(t.text, "hello **world**\nsecond");
        assert_eq!(t.selected(), "world");
        t.apply_format(FormatAction::Bold);
        assert_eq!(t.text, "hello world\nsecond");
        assert_eq!(t.selected(), "world");

        t.apply_format(FormatAction::Underline);
        assert_eq!(t.text, "hello <u>world</u>\nsecond");
        t.apply_format(FormatAction::Underline);
        assert_eq!(t.text, "hello world\nsecond");

        t.caret = 8;
        t.anchor = 8;
        t.apply_format(FormatAction::Strike);
        assert_eq!(t.text, "hello wo~~~~rld\nsecond");
        assert_eq!(t.caret, 10);

        t.set("line one\nline two\nhi");
        t.go(Move::LineStart, false);
        assert_eq!(t.caret, 18);
        t.go(Move::LineEnd, false);
        assert_eq!(t.caret, 20);
        t.go(Move::Up, false);
        assert_eq!(t.caret, 11);
        t.go(Move::Up, false);
        assert_eq!(t.caret, 2);
        t.go(Move::Down, false);
        assert_eq!(t.caret, 11);
    }
    #[test]
    fn bullet_toggle_multiple_lines() {
        let mut t = TextBox::new_multiline("one\ntwo\nthree");
        t.select_all();
        t.apply_format(FormatAction::Bullet);
        assert_eq!(t.text, "- one\n- two\n- three");
        t.apply_format(FormatAction::Bullet);
        assert_eq!(t.text, "one\ntwo\nthree");
    }
}

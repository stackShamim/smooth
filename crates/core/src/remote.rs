//! What other programs may ask of the running copy: the words of `smoothctl`, and the answers.
//!
//! The words are understood by the running copy, not by `smoothctl`, so an old `smoothctl` knows the commands of a new Smooth.
use crate::date::{exact, Date};
use crate::quickadd::duration;
use crate::store::Todo;
use serde_json::{json, Value};

pub const HELP: &str = "stackedctl [--json] command
  status                   timer, focus, do not disturb and the to-do list
  todo                     the to-do list
  todo add TEXT            add to it; with a time in it (\"Dentist tomorrow 3pm\") it goes to the calendar
  todo add --plain TEXT    add it word for word, whatever days and times it mentions
  todo done WHICH          tick it off; WHICH is its number in the list, or a part of its text
  todo undo WHICH          not done after all
  todo remove WHICH        delete it
  focus [TIME]             a focus timer, which holds back notifications: 25, 45m, 1h 30m
  focus stop
  timer TIME               an ordinary timer; there is one timer, so a new one takes its place
  timer pause | resume | stop
  dnd on | off             do not disturb
  say TITLE [TEXT]         show a message in the pill
  help, version

--json prints the whole answer: {\"ok\", \"text\", \"state\"}.
Ends with 0 when it was done, 1 when it was not, 2 when Stacked cannot be reached.";

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Status,
    Todos,
    TodoAdd {
        text: String,
        plain: bool,
    },
    /// Tick off, or take the tick away.
    TodoDone(String, bool),
    TodoRemove(String),
    /// Seconds, or as long as in the settings.
    Focus(Option<i64>),
    FocusStop,
    Timer(i64),
    /// Pause, or go on.
    Pause(bool),
    TimerStop,
    /// Do not disturb.
    Quiet(bool),
    Say {
        title: String,
        body: String,
    },
}

pub fn parse(words: &[String]) -> Result<Command, String> {
    let words: Vec<&str> = words.iter().map(|w| w.trim()).collect();
    let all = |w: &[&str]| w.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    let some = |w: &[&str], what: &str| Some(all(w)).filter(|t| !t.is_empty()).ok_or(format!("{what} is missing"));
    let time = |w: &[&str]| duration(&all(w)).ok_or(format!("not a length of time, up to a day: \"{}\"", all(w)));
    Ok(match &words[..] {
        ["status"] => Command::Status,
        ["todo"] | ["todo", "list"] => Command::Todos,
        ["todo", "add", "--plain", t @ ..] => Command::TodoAdd { text: some(t, "the text")?, plain: true },
        ["todo", "add", t @ ..] => Command::TodoAdd { text: some(t, "the text")?, plain: false },
        ["todo", "done", t @ ..] => Command::TodoDone(some(t, "which to-do")?, true),
        ["todo", "undo", t @ ..] => Command::TodoDone(some(t, "which to-do")?, false),
        ["todo", "remove", t @ ..] => Command::TodoRemove(some(t, "which to-do")?),
        ["focus"] | ["focus", "on"] => Command::Focus(None),
        ["focus", "stop" | "off"] => Command::FocusStop,
        ["focus", t @ ..] => Command::Focus(Some(time(t)?)),
        ["timer", "pause"] => Command::Pause(true),
        ["timer", "resume"] => Command::Pause(false),
        ["timer", "stop"] => Command::TimerStop,
        ["timer", t @ ..] => Command::Timer(time(t)?),
        ["dnd", "on"] => Command::Quiet(true),
        ["dnd", "off"] => Command::Quiet(false),
        ["say", title, body @ ..] if !title.is_empty() => Command::Say { title: all(&[title]), body: all(body) },
        _ => return Err(format!("not a command: \"{}\". See: smoothctl help", all(&words))),
    })
}

/// The to-do someone means: by its number, its whole text, or a part only one of them has.
pub fn find(todos: &[Todo], which: &str) -> Result<usize, String> {
    if let Some(i) = which.trim_start_matches('#').parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|i| *i < todos.len()) {
        return Ok(i);
    }
    let low = which.to_lowercase();
    let having = |f: &dyn Fn(&str) -> bool| todos.iter().enumerate().filter(|(_, t)| f(&t.text.to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>();
    let mut hits = having(&|t| t == low);
    if hits.is_empty() {
        hits = having(&|t| t.contains(&low));
    }
    match hits[..] {
        [i] => Ok(i),
        [] => Err(format!("no to-do like \"{which}\"")),
        _ => Err(format!("several to-dos match \"{which}\":\n{}", hits.iter().map(|i| line(*i, &todos[*i])).collect::<Vec<_>>().join("\n"))),
    }
}

fn line(i: usize, t: &Todo) -> String {
    format!("{}. [{}] {}", i + 1, if t.done { "x" } else { " " }, t.text)
}
pub fn list(todos: &[Todo]) -> String {
    if todos.is_empty() {
        return "Nothing to do".into();
    }
    todos.iter().enumerate().map(|(i, t)| line(i, t)).collect::<Vec<_>>().join("\n")
}
pub fn day(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.y, d.m, d.d)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Running {
    pub left: i64,
    pub total: i64,
    pub paused: bool,
    pub focus: bool,
}
impl Running {
    pub fn text(&self) -> String {
        format!("{}: {} left of {}{}", if self.focus { "Focus" } else { "Timer" }, exact(self.left), exact(self.total), if self.paused { ", paused" } else { "" })
    }
}

/// What can be asked about.
pub struct State<'a> {
    pub timer: Option<Running>,
    pub do_not_disturb: bool,
    pub todos: &'a [Todo],
}
impl State<'_> {
    pub fn text(&self) -> String {
        let timer = self.timer.map_or("No timer".into(), |t| t.text());
        format!("{timer}\nDo not disturb: {}\n{}", if self.do_not_disturb { "on" } else { "off" }, list(self.todos))
    }
    fn json(&self) -> Value {
        json!({
            "timer": self.timer.map(|t| json!({ "seconds_left": t.left, "seconds": t.total, "paused": t.paused, "focus": t.focus })),
            "focus": self.timer.is_some_and(|t| t.focus),
            "do_not_disturb": self.do_not_disturb,
            "todos": self.todos.iter().enumerate().map(|(i, t)| json!({ "number": i + 1, "text": t.text, "done": t.done, "day": day(t.day) })).collect::<Vec<_>>(),
        })
    }
}

/// One line, which is how it travels.
pub fn answer(r: &Result<String, String>, state: Option<&State>) -> String {
    let (Ok(text) | Err(text)) = r;
    json!({ "ok": r.is_ok(), "text": text, "state": state.map(|s| s.json()) }).to_string()
}
/// The question: a list of words.
pub fn words(line: &str) -> Result<Vec<String>, String> {
    serde_json::from_str(line).map_err(|_| "expected one line with a JSON list of words, such as [\"todo\", \"add\", \"Buy milk\"]".into())
}

/// The pipe the copy with this data folder listens on.
pub fn pipe(home: &str) -> String {
    let home: String = home.trim_end_matches(['\\', '/']).chars().map(|c| if matches!(c, '\\' | '/' | ':') { '-' } else { c }).collect();
    format!(r"\\.\pipe\{}-{home}", crate::APP)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(s: &[&str]) -> Result<Command, String> {
        parse(&s.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }
    fn todo(text: &str, done: bool) -> Todo {
        Todo { text: text.into(), done, day: Date::new(2026, 12, 26) }
    }
    #[test]
    fn understands_words() {
        use Command::*;
        for (s, c) in [
            (&["status"][..], Status),
            (&["todo"], Todos),
            (&["todo", "add", "Buy milk"], TodoAdd { text: "Buy milk".into(), plain: false }),
            (&["todo", "add", "Buy", "oat\n milk"], TodoAdd { text: "Buy oat milk".into(), plain: false }),
            (&["todo", "add", "--plain", "Ship by Friday"], TodoAdd { text: "Ship by Friday".into(), plain: true }),
            (&["todo", "done", "2"], TodoDone("2".into(), true)),
            (&["todo", "undo", "milk"], TodoDone("milk".into(), false)),
            (&["todo", "remove", "milk"], TodoRemove("milk".into())),
            (&["focus"], Focus(None)),
            (&["focus", "1h", "30m"], Focus(Some(5400))),
            (&["focus", "off"], FocusStop),
            (&["timer", "10"], Timer(600)),
            (&["timer", "pause"], Pause(true)),
            (&["timer", "resume"], Pause(false)),
            (&["dnd", "on"], Quiet(true)),
            (&["say", "Done", "All", "green"], Say { title: "Done".into(), body: "All green".into() }),
        ] {
            assert_eq!(ask(s), Ok(c), "{s:?}");
        }
        for s in [&[][..], &["todo", "add"], &["todo", "add", " "], &["todo", "eat"], &["todo", "done"], &["focus", "hard"], &["timer"], &["timer", "0"], &["dnd"], &["say"], &["say", ""]] {
            assert!(ask(s).is_err(), "{s:?}");
        }
    }
    #[test]
    fn finds_the_one_that_is_meant() {
        let t = [todo("Buy milk", false), todo("Buy oat milk", true), todo("Fix 7 bugs", false)];
        assert_eq!(find(&t, "2"), Ok(1));
        assert_eq!(find(&t, "#3"), Ok(2));
        assert_eq!(find(&t, "buy MILK"), Ok(0));
        assert_eq!(find(&t, "oat"), Ok(1));
        // Not a number of the list, but a part of a text.
        assert_eq!(find(&t, "7"), Ok(2));
        assert!(find(&t, "0").is_err());
        assert!(find(&t, "bread").is_err());
        assert!(find(&t, "milk").unwrap_err().contains("2. [x] Buy oat milk"));
    }
    #[test]
    fn answers_in_one_line() {
        let t = [todo("Say \"hi\"\nżółć", false)];
        let s = State { timer: Some(Running { left: 90, total: 1500, paused: true, focus: true }), do_not_disturb: false, todos: &t };
        let a = answer(&Ok(s.text()), Some(&s));
        assert!(!a.contains('\n'));
        let v: Value = serde_json::from_str(&a).unwrap();
        assert_eq!(v["ok"], true);
        assert!(v["text"].as_str().unwrap().starts_with("Focus: 1m 30s left of 25m, paused\nDo not disturb: off\n1. [ ] Say"));
        assert_eq!(v["state"]["timer"]["seconds_left"], 90);
        assert_eq!(v["state"]["todos"][0]["day"], "2026-12-26");
        assert_eq!(serde_json::from_str::<Value>(&answer(&Err("no".into()), None)).unwrap(), json!({ "ok": false, "text": "no", "state": null }));
        assert_eq!(words("[\"todo\"]"), Ok(vec!["todo".to_string()]));
        assert!(words("{}").is_err());
    }
    #[test]
    fn a_pipe_for_each_folder() {
        assert_eq!(pipe(r"C:\Users\a\AppData\Local\Smooth\"), r"\\.\pipe\Stacked-C--Users-a-AppData-Local-Smooth");
        assert_eq!(pipe("C:/x"), pipe(r"C:\x"));
    }
}

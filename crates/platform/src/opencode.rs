//! The OpenCode app on this computer: the sessions it keeps for the agents, and the limits it knows.
//! Nothing is written in its files.
use crate::sqlite::Db;
use smooth_core::agents::Row;
use std::ffi::{CStr, CString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Its database, if OpenCode has been used on this computer.
pub fn database() -> Option<PathBuf> {
    let dir = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let data = dir("XDG_DATA_HOME").or_else(|| Some(dir("USERPROFILE")?.join(r".local\share")))?;
    Some(data.join(r"opencode\opencode.db")).filter(|f| f.is_file())
}
/// Changes whenever something was written.
pub fn stamp(db: &Path) -> Option<(u64, SystemTime)> {
    // New entries go to a second file first. The time in the folder lags behind, only an open file tells the real one.
    let m = File::open(db.with_extension("db-wal")).or_else(|_| File::open(db)).ok()?.metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Since version 2 a session says itself how it goes. `?1` is now, in thousandths of a second. Whoever crashes says nothing any more, so
/// a run has to have been heard of within half a day.
const SESSIONS: &str = "
s AS (SELECT *, COALESCE(time_busy > COALESCE(time_idle, 0), 0) AND time_updated > ?1 - 43200000 AS busy FROM session_v2
  WHERE time_updated > ?1 - 172800000 AND time_archived IS NULL)
SELECT id, title, directory, parent_id, time_busy,
  CASE WHEN busy THEN 'running' WHEN idle_outcome = 'succeeded' THEN 'completed' WHEN idle_outcome = 'failed' THEN 'failed' END,
  CASE WHEN busy AND EXISTS (SELECT 1 FROM session_part p WHERE p.session_id = s.id AND p.type = 'tool'
    AND json_extract(p.data, '$.name') = 'question' AND json_extract(p.data, '$.state.status') = 'running') THEN 'user_input' END
FROM s";
/// Before that only its last message tells. One that ends with the use of a tool is followed by another. After half an hour without a word
/// nothing goes on any more, but a question can wait for half a day.
const OLDER: &str = "
s AS (SELECT s.*, m.id AS last, m.data, json_extract(m.data, '$.error.name') AS error,
    COALESCE((SELECT MAX(p.time_updated) FROM part p WHERE p.message_id = m.id), m.time_created) AS heard
  FROM session s LEFT JOIN message m ON m.id = (SELECT n.id FROM message n WHERE n.session_id = s.id ORDER BY n.time_created DESC, n.id DESC LIMIT 1)
  WHERE s.time_updated > ?1 - 172800000 AND s.time_archived IS NULL)
SELECT id, title, directory, parent_id, last,
  CASE WHEN error = 'MessageAbortedError' THEN '' WHEN error IS NOT NULL THEN 'failed'
    WHEN json_extract(data, '$.time.completed') IS NOT NULL AND COALESCE(json_extract(data, '$.finish'), '') NOT IN ('tool-calls', 'unknown') THEN 'completed'
    WHEN heard > ?1 - 1800000 THEN 'running' END,
  CASE WHEN heard > ?1 - 43200000 AND EXISTS (SELECT 1 FROM part p WHERE p.message_id = last
    AND json_extract(p.data, '$.tool') = 'question' AND json_extract(p.data, '$.state.status') = 'running') THEN 'user_input' END
FROM s";

/// `None` when there is no such database, or one of a version this does not understand.
pub fn read(db: &Path) -> Option<Vec<Row>> {
    sessions(&Db::open(db)?, "", crate::util::now() * 1000)
}
/// `tables`: takes the place of those in the database.
fn sessions(db: &Db, tables: &str, now: i64) -> Option<Vec<Row>> {
    let ask = |what: &str| db.rows(&CString::new(format!("WITH {tables}{what}")).ok()?, now);
    // After an update both are there, but only one is still written to.
    let rows = ask(SESSIONS).filter(|r| !r.is_empty()).or_else(|| ask(OLDER))?;
    let row = |v: Vec<String>| {
        let [id, title, directory, parent, run, status, request] = <[String; 7]>::try_from(v).ok()?;
        let project = directory.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default().to_string();
        let title = if title.trim().is_empty() { "OpenCode".into() } else { title };
        Some(Row { id, title, project, parent, run, status, request, ..Default::default() })
    };
    rows.into_iter().map(row).collect()
}

/// The address that shows a session in the app of OpenCode, or in OpenChamber.
pub fn link(app: &str, session: &str) -> String {
    let id = smooth_core::search::encode(session);
    if app.starts_with("OpenChamber") {
        format!("openchamber://session/{id}?host=local")
    } else {
        format!("opencode://session/{id}")
    }
}

/// What the desktop app last wrote about its limits, in its own state database.
const STATE: &CStr = c"SELECT key, value, updated_at FROM state WHERE name = 'opencode.global.dat' AND key IN ('free-limit', 'rune.outbox.sidecar_url')";

/// The folders of the OpenCode desktop app that have a state database: `%APPDATA%\rune-opencode.stable` and its like.
fn folders() -> Vec<PathBuf> {
    let Some(base) = std::env::var_os("APPDATA").map(PathBuf::from) else { return vec![] };
    std::fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains("opencode")) && p.join("opencode.sqlite").exists())
        .collect()
}

/// Whether the OpenCode desktop app is on this computer.
pub fn present() -> bool {
    !folders().is_empty()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desktop {
    /// The `free-limit` state value, `{"resetAt": ms}`, and when it was written, in ms.
    pub free: Option<(String, i64)>,
    /// Addresses where the local server of the app may be listening.
    pub servers: Vec<String>,
}

/// Rows of a query on an SQLite database of OpenCode, as text. The apps keep their databases open in a way
/// that may keep others out, so when one cannot be read in place, a copy of it and its write-ahead log is read.
fn read_rows(path: &std::path::Path, sql: &CStr, arg: i64) -> Option<Vec<Vec<String>>> {
    if let Some(rows) = Db::open(path).and_then(|db| db.rows(sql, arg)) {
        return Some(rows);
    }
    let dir = std::env::temp_dir().join(format!("smooth-opencode-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let name = path.file_name()?;
    let copy = dir.join(name);
    let mut ok = std::fs::copy(path, &copy).is_ok();
    for ext in ["-wal", "-shm"] {
        let from = PathBuf::from(format!("{}{ext}", path.display()));
        let to = dir.join(format!("{}{ext}", name.to_string_lossy()));
        if from.exists() && std::fs::copy(&from, &to).is_err() && ext == "-wal" {
            ok = false;
        }
    }
    let rows = if ok {
        Db::open(&copy).and_then(|db| db.rows(sql, arg))
    } else {
        None
    };
    let _ = std::fs::remove_dir_all(&dir);
    rows
}

/// What the desktop app last wrote. `None` when it is not on this computer or its database cannot be read right now.
pub fn desktop() -> Option<Desktop> {
    let folder = folders().into_iter().max_by_key(|p| std::fs::metadata(p.join("opencode.sqlite")).and_then(|m| m.modified()).ok())?;
    let rows = read_rows(&folder.join("opencode.sqlite"), STATE, 0)?;
    let mut d = Desktop::default();
    for r in rows {
        let Ok([key, value, at]) = <[String; 3]>::try_from(r) else { continue };
        match key.as_str() {
            "free-limit" => d.free = at.parse().ok().map(|t| (value, t)),
            "rune.outbox.sidecar_url" => d.servers = value.split('"').filter(|s| s.starts_with("http://")).map(str::to_string).collect(),
            _ => {}
        }
    }
    Some(d)
}

/// How the free models of OpenCode were used in the last 24 hours, from the server's own message log.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreeUse {
    /// Successful requests to the free models in the last 24 hours.
    pub recent: usize,
    /// How many requests there were in the 24 hours before the limit was last reached: how large a day's
    /// allowance was then. `None` when the limit was not reached within the last month.
    pub last_day: Option<usize>,
}

const DAY_MS: i64 = 24 * 3600 * 1000;
const REQUESTS: &CStr = c"SELECT time_created, data FROM session_message WHERE type = 'assistant' AND time_created >= ?1";
const LAST_HIT: &CStr = c"SELECT time_created FROM session_message WHERE type = 'assistant' AND data LIKE '%provider.free-limit%' ORDER BY time_created DESC LIMIT 1";

/// Times of the requests that went through to the free models among rows of `session_message`.
fn free_times(rows: &[Vec<String>]) -> Vec<i64> {
    rows.iter()
        .filter_map(|r| {
            let at = r.first()?.parse::<i64>().ok()?;
            smooth_core::usage::opencode_request(r.get(1)?).then_some(at)
        })
        .collect()
}

/// Counts the requests to the free models of OpenCode in the last day, from the database of its local server.
/// `None` when that database is not there.
pub fn free_use(now: i64) -> Option<FreeUse> {
    let home = PathBuf::from(std::env::var_os("USERPROFILE")?);
    let path = home.join(r".local\share\opencode\opencode.db");
    let now_ms = now * 1000;
    // A limit reached a month ago says little about the allowance of today.
    let hit = read_rows(&path, LAST_HIT, 0)
        .and_then(|rows| rows.first()?.first()?.parse::<i64>().ok())
        .filter(|at| *at <= now_ms + 60_000 && now_ms - *at <= 30 * DAY_MS);
    let from = hit.map_or(now_ms, |at| at.min(now_ms)) - DAY_MS;
    let rows = read_rows(&path, REQUESTS, from)?;
    let times = free_times(&rows);
    let count = |lo: i64, hi: i64| times.iter().filter(|t| (lo..=hi).contains(t)).count();
    Some(FreeUse { recent: count(now_ms - DAY_MS, now_ms + 60_000), last_day: hit.map(|at| count(at - DAY_MS, at)) })
}

fn password_of(text: &str) -> Option<String> {
    let after = text.split_once("\"password\"").map(|(_, r)| r)?;
    let rest = after.split_once(':')?.1.trim_start().strip_prefix('"')?;
    let (value, _) = rest.split_once('"')?;
    (!value.is_empty()).then(|| value.to_string())
}

/// The password of the local OpenCode server, from the settings of the command line one.
fn password() -> Option<String> {
    let home = PathBuf::from(std::env::var_os("USERPROFILE")?);
    password_of(&std::fs::read_to_string(home.join(r".config\opencode\service.json")).ok()?)
}

fn base64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in input.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18 & 63) as usize] as char);
        out.push(T[(n >> 12 & 63) as usize] as char);
        out.push(if c.len() > 1 { T[(n >> 6 & 63) as usize] as char } else { '=' });
        out.push(if c.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// What the local OpenCode server answers about the usage limits of the account it is signed in to.
/// `None` when OpenCode is not running, or says nothing about limits.
pub fn usage_limits(d: &Desktop) -> Option<String> {
    let token = base64(format!("opencode:{}", password()?).as_bytes());
    let headers = format!("Authorization: Basic {token}\r\n");
    d.servers.iter().find_map(|base| {
        let url = format!("{}/api/experimental/usage/limits", base.trim_end_matches('/'));
        crate::web::local(&url, &headers).ok().filter(|t| t.contains("\"data\""))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::agents::{agents, Maker, Phase};
    const NOW: i64 = 1_800_000_000_000;
    const MINUTE: i64 = 60_000;

    fn phases(tables: &str) -> Vec<(String, String, Phase)> {
        let db = Db::open(Path::new(":memory:")).unwrap();
        let rows = sessions(&db, tables, NOW).unwrap();
        agents(&rows, Maker::OpenCode).into_iter().map(|a| (a.id, a.project, a.phase)).collect()
    }
    #[test]
    fn a_session_says_how_it_goes() {
        let s = |id: &str, parent: &str, busy: i64, idle: &str, outcome: &str, ago: i64| format!("('{id}', 'T', 'C:/work/{id}/', {parent}, {}, {idle}, '{outcome}', {}, NULL)", NOW - busy, NOW - ago);
        let sessions = [
            s("done", "NULL", 9, &(NOW - 5).to_string(), "succeeded", 5),
            s("works", "NULL", 5, &(NOW - 9).to_string(), "succeeded", 5),
            s("asks", "NULL", 5, "NULL", "", 5),
            s("crashed", "NULL", 5, "NULL", "", 800 * MINUTE),
            s("stopped", "NULL", 9, &(NOW - 5).to_string(), "interrupted", 5),
            s("helper", "'works'", 5, "NULL", "", 5),
            s("old", "NULL", 5, "NULL", "", 3000 * MINUTE),
        ];
        let part = |of: &str, status: &str| format!("('{of}', 'tool', '{{\"name\":\"question\",\"state\":{{\"status\":\"{status}\"}}}}')");
        let tables = format!(
            "session_v2(id, title, directory, parent_id, time_busy, time_idle, idle_outcome, time_updated, time_archived) AS (VALUES {}),
             session_part(session_id, type, data) AS (VALUES {}, {}),",
            sessions.join(","),
            part("asks", "running"),
            part("works", "completed")
        );
        let want = [("done", Phase::Done), ("works", Phase::Working), ("asks", Phase::Question), ("crashed", Phase::Idle), ("stopped", Phase::Idle)];
        assert_eq!(phases(&tables), want.map(|(id, p)| (id.to_string(), id.to_string(), p)));
    }
    #[test]
    fn older_ones_are_known_by_their_last_message() {
        // What the last message says, what its last part does, and how long ago that was.
        let of = |message: &str, part: &str, ago: i64| {
            let at = NOW - ago * MINUTE;
            let tables = format!(
                "session(id, title, directory, parent_id, time_updated, time_archived) AS (VALUES ('a', '', 'C:\\work', NULL, {at}, NULL)),
                 message(id, session_id, time_created, data) AS (VALUES ('m1', 'a', 1, '{{\"time\":{{\"completed\":1}}}}'), ('m2', 'a', 2, '{message}')),
                 part(message_id, time_updated, data) AS (VALUES ('m2', {at}, '{part}')),"
            );
            phases(&tables)[0].2
        };
        let question = r#"{"type":"tool","tool":"question","state":{"status":"running"}}"#;
        for (message, part, ago, phase) in [
            (r#"{"role":"user"}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{}}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{}}"#, "{}", 31, Phase::Idle),
            (r#"{"role":"assistant","time":{}}"#, question, 31, Phase::Question),
            (r#"{"role":"assistant","time":{}}"#, question, 800, Phase::Idle),
            (r#"{"role":"assistant","time":{"completed":5},"finish":"tool-calls"}"#, "{}", 1, Phase::Working),
            (r#"{"role":"assistant","time":{"completed":5},"finish":"stop"}"#, "{}", 31, Phase::Done),
            (r#"{"role":"assistant","time":{"completed":5},"error":{"name":"MessageAbortedError"}}"#, "{}", 1, Phase::Idle),
            (r#"{"role":"assistant","time":{"completed":5},"error":{"name":"APIError"}}"#, "{}", 1, Phase::Failed),
        ] {
            assert_eq!(of(message, part, ago), phase, "{message} {part} {ago}");
        }
    }
    #[test]
    fn a_database_of_another_kind_is_none() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        assert!(sessions(&db, "", NOW).is_none());
        assert_eq!([link("OpenCode", "ses_a b"), link("OpenChamber", "ses_a")], ["opencode://session/ses_a%20b", "openchamber://session/ses_a?host=local"]);
    }
    #[test]
    fn writes_basic_auth() {
        assert_eq!(base64(b"opencode:abc"), "b3BlbmNvZGU6YWJj");
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(base64(b"ab"), "YWI=");
    }
    #[test]
    fn reads_the_password() {
        assert_eq!(password_of("{\n  \"password\": \"abc_123-XYZ\"\n}").as_deref(), Some("abc_123-XYZ"));
        assert_eq!(password_of(r#"{"password": ""}"#), None);
        assert_eq!(password_of("{}"), None);
    }
    #[test]
    fn counts_only_the_free_requests_that_went_through() {
        let row = |t: &str, d: &str| vec![t.to_string(), d.to_string()];
        let times = free_times(&[
            row("1000", r#"{"model":{"id":"deepseek-v4.1-flash-free","providerID":"opencode"}}"#),
            row("2000", r#"{"model":{"providerID":"opencode"},"error":{"status":429}}"#),
            row("3000", r#"{"model":{"providerID":"opencode-go"}}"#),
            row("4000", r#"{"model":{"providerID":"opencode"},"finish":"stop"}"#),
            row("oops", r#"{"model":{"providerID":"opencode"}}"#),
            vec!["5000".into()],
        ]);
        assert_eq!(times, [1000, 4000]);
    }
}

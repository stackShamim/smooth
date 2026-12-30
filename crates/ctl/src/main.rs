//! Hands its words to the running copy of Smooth and prints the answer.
//!
//! A program of its own, because `smooth.exe` has no console: a shell would neither wait for it nor see what it prints.
use smooth_core::{remote, APP};
use smooth_platform::{pipe, util};
use std::io::{ErrorKind, Write};
use std::process::exit;

fn main() {
    let mut args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let json = args.first().is_some_and(|a| a == "--json");
    if json {
        args.remove(0);
    }
    match args.first().map_or("", |a| a.as_str()) {
        "" | "help" | "--help" | "-h" | "/?" => return print(remote::HELP),
        "version" | "--version" => return print(&format!("{APP} {}", env!("CARGO_PKG_VERSION"))),
        _ => {}
    }
    let question = serde_json::Value::from(args).to_string();
    let (line, code) = match pipe::ask(&remote::pipe(&util::data_dir().to_string_lossy()), &question) {
        Ok(line) => {
            let ok = serde_json::from_str::<serde_json::Value>(&line).is_ok_and(|v| v["ok"] == true);
            (line, if ok { 0 } else { 1 })
        }
        Err(e) => {
            let why = match e.kind() {
                ErrorKind::NotFound => format!("{APP} is not running, or is older than stackedctl"),
                ErrorKind::PermissionDenied => format!("{APP} runs as administrator or as another user, so it cannot be asked from here"),
                _ => format!("{APP} did not answer: {e}"),
            };
            (remote::answer(&Err(why), None), 2)
        }
    };
    if json {
        print(line.trim_end());
    } else {
        let v: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
        let text = v["text"].as_str().unwrap_or(&line);
        if code == 0 {
            print(text);
        } else {
            eprintln!("{text}");
        }
    }
    exit(code);
}

/// Whoever reads this may have stopped reading, which is no reason to panic.
fn print(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

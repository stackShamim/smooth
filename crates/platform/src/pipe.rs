//! A named pipe that takes one line and answers with one line. It is how `smoothctl` reaches the running copy.
use crate::util;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Result, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::FromRawHandle;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Pipes::*;

/// Nobody has that much to say.
const LONGEST: u64 = 64 * 1024;

/// Listen from now on. `answer` is called on a thread of its own for every question.
///
/// Without a security descriptor Windows lets only the same user, administrators and the system write to a pipe, and
/// nobody from another computer gets in.
pub fn serve(name: String, answer: impl Fn(&str) -> String + Send + Sync + 'static) {
    let answer = Arc::new(answer);
    util::thread("pipe", move || {
        // The copy this one replaces may still have the name for a moment.
        let Some(mut next) = (0..20).find_map(|i| {
            std::thread::sleep(Duration::from_millis(if i == 0 { 0 } else { 500 }));
            open(&name, true).ok()
        }) else {
            return eprintln!("cannot listen on {name}");
        };
        loop {
            let came = wait(&next);
            // The next one has to exist before this one is served, or a second caller would find nothing.
            let Ok(fresh) = open(&name, false) else { return };
            let now = std::mem::replace(&mut next, fresh);
            if came {
                let answer = answer.clone();
                util::thread("pipe-answer", move || {
                    let _ = one(now, &*answer);
                });
            }
        }
    });
}
fn open(name: &str, first: bool) -> windows::core::Result<File> {
    let mode = PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { Default::default() };
    unsafe {
        let h = CreateNamedPipeW(&HSTRING::from(name), mode, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES, 4096, 4096, 0, None);
        if h.is_invalid() {
            return Err(windows::core::Error::from_thread());
        }
        Ok(File::from_raw_handle(h.0))
    }
}
/// Sleeps until somebody opens the pipe.
fn wait(f: &File) -> bool {
    use std::os::windows::io::AsRawHandle;
    match unsafe { ConnectNamedPipe(HANDLE(f.as_raw_handle()), None) } {
        Ok(()) => true,
        Err(e) => e.code() == ERROR_PIPE_CONNECTED.to_hresult(),
    }
}
fn one(f: File, answer: &dyn Fn(&str) -> String) -> Result<()> {
    let line = read(&f)?;
    (&f).write_all((answer(line.trim()) + "\n").as_bytes())?;
    // Until it has been read: closing the pipe earlier could lose it.
    f.sync_all()
}
fn read(f: &File) -> Result<String> {
    let mut line = String::new();
    BufReader::new(f.take(LONGEST)).read_line(&mut line)?;
    if line.ends_with('\n') {
        Ok(line)
    } else {
        Err(ErrorKind::UnexpectedEof.into())
    }
}

/// Ask the program that listens there.
pub fn ask(name: &str, line: &str) -> Result<String> {
    if line.len() as u64 >= LONGEST {
        return Err(Error::new(ErrorKind::InvalidInput, "too long"));
    }
    let since = Instant::now();
    let f = loop {
        // It may learn who asks, but not act in their name.
        match OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION.0).open(name) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) && since.elapsed() < Duration::from_secs(3) => std::thread::sleep(Duration::from_millis(20)),
            r => break r?,
        }
    };
    (&f).write_all((line.to_string() + "\n").as_bytes())?;
    let mut all = String::new();
    BufReader::new(&f).read_line(&mut all)?;
    if all.is_empty() {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn many_ask_at_once() {
        let name = format!(r"\\.\pipe\smooth-test-{}", std::process::id());
        serve(name.clone(), |q| q.to_uppercase());
        let since = Instant::now();
        while ask(&name, "x").is_err() {
            assert!(since.elapsed() < Duration::from_secs(5));
        }
        // One that says nothing keeps nobody waiting.
        let silent = OpenOptions::new().read(true).write(true).open(&name).unwrap();
        let all: Vec<_> = (0..16).map(|i| (i, name.clone())).map(|(i, n)| std::thread::spawn(move || (i, ask(&n, &format!("żółw {i}")).unwrap()))).collect();
        for t in all {
            let (i, a) = t.join().unwrap();
            assert_eq!(a, format!("ŻÓŁW {i}\n"));
        }
        // More than fits into the buffer of the pipe.
        assert_eq!(ask(&name, &"a".repeat(60_000)).unwrap().len(), 60_001);
        assert!(ask(&name, &"a".repeat(70_000)).is_err());
        drop(silent);
        assert_eq!(ask(&name, "b").unwrap(), "B\n");
        assert!(ask(&(name + "-nobody"), "x").is_err());
    }
}

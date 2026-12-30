//! Recent projects & connections for apps that Windows doesn't expose as Jump List files:
//! Zed (local & WSL), VS Code (local & remote), and Remote Desktop (mstsc MRU).
use crate::{sqlite::Db, util::reg_text, zed_recent};
use serde_json::Value;
use smooth_core::jumps::{Group, Jump};
use std::path::{Path, PathBuf};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

fn quote(s: &str) -> String {
    if s.contains([' ', '\t']) {
        format!("\"{}\"", s.replace('"', ""))
    } else {
        s.to_string()
    }
}

fn leaf(p: &Path) -> String {
    p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned()
}

pub(super) fn extra_group(id: &str, exe: &str) -> Option<Group> {
    let program = Path::new(exe);
    let name = program.file_name().unwrap_or_default();
    let jumps = if name.eq_ignore_ascii_case("mstsc.exe") || id.eq_ignore_ascii_case("Microsoft.Windows.RemoteDesktop") {
        let mstsc = PathBuf::from(std::env::var_os("SystemRoot")?).join(r"System32\mstsc.exe");
        desktops(&mstsc.to_string_lossy())
    } else if name.eq_ignore_ascii_case("Code.exe") {
        code_history(program).map(|json| code_projects(&json, exe)).unwrap_or_default()
    } else if name.eq_ignore_ascii_case("Zed.exe") {
        let cli = program.parent()?.join(r"bin\Zed.exe");
        let launcher = if cli.is_file() { cli.as_path() } else { program };
        zed_jumps(&launcher.to_string_lossy())
    } else {
        return None;
    };
    (!jumps.is_empty()).then(|| Group { title: "Recent".into(), jumps })
}

fn valid_server(s: &str) -> bool {
    !s.is_empty() && s.len() <= 512 && !s.starts_with('-') && s.chars().all(|c| c.is_alphanumeric() || "._-:[]%".contains(c))
}

fn desktops(mstsc: &str) -> Vec<Jump> {
    let mut out: Vec<Jump> = vec![];
    for n in 0..10 {
        let Some(host) = reg_text(HKEY_CURRENT_USER, r"Software\Microsoft\Terminal Server Client\Default", &format!("MRU{n}")) else { continue };
        if valid_server(&host) && !out.iter().any(|j| j.label.eq_ignore_ascii_case(&host)) {
            out.push(Jump { label: host.clone(), exe: mstsc.into(), args: format!("/v:{host}") });
        }
        if out.len() == 8 {
            break;
        }
    }
    out
}

fn zed_jumps(launcher: &str) -> Vec<Jump> {
    zed_recent::projects()
        .into_iter()
        .map(|p| {
            let mut label = p.paths.iter().map(|r| leaf(r)).collect::<Vec<_>>().join(", ");
            let mut args = vec![];
            if let Some(distro) = p.wsl {
                label = format!("[WSL: {distro}] {label}");
                args.push("--wsl".into());
                args.push(quote(&distro));
            }
            for root in p.paths {
                args.push(quote(&root.to_string_lossy()));
            }
            Jump { label, exe: launcher.into(), args: args.join(" ") }
        })
        .collect()
}

fn code_history(program: &Path) -> Option<String> {
    let portable = program.parent()?.join("data");
    let (shared, user) = if portable.is_dir() {
        (portable.join("shared-data"), portable.join("user-data"))
    } else {
        (PathBuf::from(std::env::var_os("USERPROFILE")?).join(".vscode-shared"), PathBuf::from(std::env::var_os("APPDATA")?).join("Code"))
    };
    [shared.join(r"sharedStorage\state.vscdb"), user.join(r"User\globalStorage\state.vscdb")]
        .into_iter()
        .find_map(|db| Db::open(&db)?.rows(c"SELECT value FROM ItemTable WHERE key='history.recentlyOpenedPathsList' LIMIT 1", 0)?.pop()?.pop())
}

fn decode(uri: &str) -> Option<String> {
    let mut bytes = uri.bytes();
    let mut out = vec![];
    while let Some(b) = bytes.next() {
        out.push(if b == b'%' {
            let hi = (bytes.next()? as char).to_digit(16)?;
            let lo = (bytes.next()? as char).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            b
        });
    }
    let text = String::from_utf8(out).ok()?;
    (!text.chars().any(char::is_control)).then_some(text)
}

fn code_projects(json: &str, exe: &str) -> Vec<Jump> {
    let Ok(history) = serde_json::from_str::<Value>(json) else { return vec![] };
    let mut out: Vec<Jump> = vec![];
    for entry in history["entries"].as_array().into_iter().flatten() {
        let (uri, workspace) = if let Some(folder) = entry["folderUri"].as_str() {
            (folder, false)
        } else if let Some(config) = entry["workspace"]["configPath"].as_str() {
            (config, true)
        } else {
            continue;
        };
        let Some(decoded) = decode(uri) else { continue };
        let label = if let Some(local) = decoded.strip_prefix("file:///") {
            let path = local.replace('/', r"\");
            let p = Path::new(&path);
            if !p.is_absolute() || !(if workspace { p.is_file() } else { p.is_dir() }) {
                continue;
            }
            leaf(p)
        } else if uri.starts_with("vscode-remote://") {
            let authority = decoded.trim_start_matches("vscode-remote://").split('/').next().unwrap_or_default();
            let remote = authority.replace("wsl+", "WSL: ").replace("ssh-remote+", "SSH: ");
            format!("{} [{remote}]", leaf(Path::new(&decoded)))
        } else {
            continue;
        };
        let flag = if workspace { "--file-uri" } else { "--folder-uri" };
        let args = format!("{flag} {}", quote(uri));
        if out.iter().any(|j| j.args == args) {
            continue;
        }
        out.push(Jump { label, exe: exe.into(), args });
        if out.len() == 8 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_projects_parse_remote_and_workspace_uris() {
        let json = r#"{"entries":[
            {"fileUri":"file:///c%3A/temp/note.txt"},
            {"folderUri":"vscode-remote://wsl%2BUbuntu/home/dev/my%20app"},
            {"folderUri":"vscode-remote://wsl%2BUbuntu/home/dev/my%20app"},
            {"folderUri":"vscode-remote://wsl+Ubuntu/home/%00"},
            {"workspace":{"configPath":"vscode-remote://ssh-remote+host/dev/test.code-workspace"}},
            {"folderUri":"https://example.invalid/test"}
        ]}"#;
        let out = code_projects(json, r"C:\VSCode\Code.exe");
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].label, "my app [WSL: Ubuntu]");
        assert_eq!(out[0].args, "--folder-uri vscode-remote://wsl%2BUbuntu/home/dev/my%20app");
        assert_eq!(out[1].args, "--file-uri vscode-remote://ssh-remote+host/dev/test.code-workspace");
    }

    #[test]
    fn valid_server_rejects_flags_and_spaces() {
        assert!(valid_server("[2001:db8::1]:3389"));
        assert!(!valid_server("host /admin"));
        assert!(!valid_server("/edit"));
        assert!(!valid_server(""));
    }
}

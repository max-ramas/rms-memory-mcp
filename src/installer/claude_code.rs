//! Claude Code has its own user-scoped MCP registry (`~/.claude.json`).
//! Register through its CLI instead of editing that file or Claude Desktop's config.

use anyhow::{Context, Result, bail};
use dialoguer::{Confirm, theme::ColorfulTheme};
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SERVER_NAME: &str = "rms-memory";

pub fn find_cli(home: &Path) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd", "claude.bat"]
    } else {
        &["claude"]
    };
    let dirs = env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .chain(fallback_dirs(home));
    dirs.flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| path.is_file())
}

/// Usual install locations, for hosts that start us with a minimal PATH
/// (a GUI launched from Finder does not inherit the shell's).
fn fallback_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![
        home.join(".local/bin"),
        home.join(".claude/local"),
        home.join(".npm-global/bin"),
    ];
    if cfg!(unix) {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }
    dirs
}

fn config_path(home: &Path) -> PathBuf {
    env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.to_path_buf())
        .join(".claude.json")
}

fn user_entry(home: &Path) -> Result<Option<Value>> {
    let path = config_path(home);
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Cannot read Claude Code config {}", path.display()))?;
    let config: Value = serde_json::from_str(&content)
        .with_context(|| format!("Cannot parse Claude Code config {}", path.display()))?;
    if !config.is_object() {
        bail!(
            "Claude Code config is not a JSON object: {}",
            path.display()
        );
    }
    match config.get("mcpServers") {
        Some(servers) if !servers.is_object() => {
            bail!(
                "Claude Code mcpServers is not a JSON object: {}",
                path.display()
            )
        }
        Some(servers) => Ok(servers.get(SERVER_NAME).cloned()),
        None => Ok(None),
    }
}

fn same_server(entry: &Value, executable: &Path) -> bool {
    let path_dirs: Vec<_> = env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .collect();
    same_server_in_path(entry, executable, &path_dirs)
}

fn same_server_in_path(entry: &Value, executable: &Path, path_dirs: &[PathBuf]) -> bool {
    let command = entry.get("command").and_then(Value::as_str);
    let args = entry.get("args").and_then(Value::as_array);
    let stdio = entry
        .get("type")
        .and_then(Value::as_str)
        .is_none_or(|kind| kind == "stdio");
    stdio
        && args.is_some_and(|args| args.len() == 1 && args[0] == "serve")
        && command.is_some_and(|command| {
            let configured = Path::new(command);
            if configured == executable {
                return true;
            }
            let resolved = if configured.components().count() == 1 {
                path_dirs
                    .iter()
                    .map(|dir| dir.join(command))
                    .find(|path| path.is_file())
            } else {
                Some(configured.to_path_buf())
            };
            resolved.is_some_and(|path| {
                matches!(
                    (fs::canonicalize(path), fs::canonicalize(executable)),
                    (Ok(configured), Ok(expected)) if configured == expected
                )
            })
        })
}

fn is_rms_memory_server(entry: &Value) -> bool {
    let Some(command) = entry.get("command").and_then(Value::as_str) else {
        return false;
    };
    let name = Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .trim_end_matches(".exe");
    name == SERVER_NAME
        && entry.get("args") == Some(&serde_json::json!(["serve"]))
        && entry
            .get("type")
            .and_then(Value::as_str)
            .is_none_or(|kind| kind == "stdio")
}

pub fn install(
    home: &Path,
    claude: &Path,
    executable: &Path,
    auto_yes: bool,
    dry_run: bool,
) -> Result<()> {
    let path = config_path(home);
    if let Some(entry) = user_entry(home)? {
        if same_server(&entry, executable) {
            println!(
                "[✅] Already configured in Claude Code ({})",
                path.display()
            );
        } else {
            bail!(
                "Claude Code already has a different user-scoped rms-memory server in {}. Leaving it unchanged; inspect it with `claude mcp get rms-memory`.",
                path.display()
            );
        }
        return Ok(());
    }

    if dry_run {
        println!(
            "[DRY-RUN] Claude Code: claude mcp add --scope user rms-memory -- {} serve",
            executable.display()
        );
        return Ok(());
    }
    if !auto_yes
        && !Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Register rms-memory for Claude Code in user scope?")
            .default(true)
            .interact()?
    {
        println!("Skipping Claude Code");
        return Ok(());
    }

    let output = Command::new(claude)
        .args(["mcp", "add", "--scope", "user", SERVER_NAME, "--"])
        .arg(executable)
        .arg("serve")
        .current_dir(home)
        .output()
        .with_context(|| format!("Cannot launch Claude Code CLI {}", claude.display()))?;
    // Another installer may have registered it between our read and the CLI call.
    if !output.status.success()
        && !user_entry(home)?.is_some_and(|entry| same_server(&entry, executable))
    {
        let detail = if output.stderr.is_empty() {
            &output.stdout
        } else {
            &output.stderr
        };
        bail!(
            "Claude Code MCP registration failed ({}): {}",
            output.status,
            String::from_utf8_lossy(detail).trim()
        );
    }
    if !user_entry(home)?.is_some_and(|entry| same_server(&entry, executable)) {
        bail!(
            "Claude Code did not save the expected user-scoped MCP server in {}",
            path.display()
        );
    }
    println!(
        "[✅] Successfully added to Claude Code ({})",
        path.display()
    );
    Ok(())
}

pub fn uninstall(home: &Path, claude: &Path, auto_yes: bool, dry_run: bool) -> Result<bool> {
    let Some(entry) = user_entry(home)? else {
        return Ok(false);
    };
    if !is_rms_memory_server(&entry) {
        eprintln!(
            "[⚠️] Claude Code user-scoped rms-memory entry is not the expected stdio server; leaving it unchanged."
        );
        return Ok(false);
    }
    if dry_run {
        println!("[DRY-RUN] Planning to remove rms-memory from Claude Code user scope");
        return Ok(true);
    }
    if !auto_yes
        && !Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Remove rms-memory from Claude Code user scope?")
            .default(true)
            .interact()?
    {
        return Ok(false);
    }
    let output = Command::new(claude)
        .args(["mcp", "remove", "--scope", "user", SERVER_NAME])
        .current_dir(home)
        .output()
        .with_context(|| format!("Cannot launch Claude Code CLI {}", claude.display()))?;
    if !output.status.success() {
        bail!("Claude Code MCP removal failed ({})", output.status);
    }
    if user_entry(home)?.is_some() {
        bail!("Claude Code did not remove the user-scoped rms-memory server");
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_exact_stdio_server_and_rejects_other_entries() {
        let exe = Path::new("/opt/bin/rms-memory");
        assert!(same_server(
            &serde_json::json!({"type":"stdio","command":"/opt/bin/rms-memory","args":["serve"]}),
            exe
        ));
        assert!(!same_server(
            &serde_json::json!({"type":"http","url":"https://example.com"}),
            exe
        ));
        assert!(!same_server(
            &serde_json::json!({"command":"/opt/bin/rms-memory","args":["serve","--http"]}),
            exe
        ));
        assert!(is_rms_memory_server(
            &serde_json::json!({"command":"/opt/bin/rms-memory","args":["serve"]})
        ));
        assert!(!is_rms_memory_server(
            &serde_json::json!({"command":"/opt/bin/other","args":["serve"]})
        ));
    }

    #[test]
    fn recognizes_the_same_executable_when_claude_saved_a_path_command() {
        let home = tempfile::tempdir().unwrap();
        let binary = home.path().join("rms-memory");
        fs::write(&binary, b"fixture").unwrap();
        assert!(same_server_in_path(
            &serde_json::json!({"command":"rms-memory","args":["serve"]}),
            &binary,
            &[home.path().to_path_buf()]
        ));
    }

    #[test]
    fn missing_or_unrelated_config_has_no_user_entry() {
        let home = tempfile::tempdir().unwrap();
        assert!(user_entry(home.path()).unwrap().is_none());
        fs::write(
            home.path().join(".claude.json"),
            r#"{"mcpServers":{"other":{"command":"other"}}}"#,
        )
        .unwrap();
        assert!(user_entry(home.path()).unwrap().is_none());
    }
}

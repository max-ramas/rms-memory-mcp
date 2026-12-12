//! Retention for the dialogs archive: sessions without activity for `retention_days` are removed
//! from the archive and the search index. The files the AI tools keep themselves are never touched.
//!
//! A removed session stays in `.state.json` as a tombstone, otherwise the next pass would copy it
//! again from a source that still exists. It is collected again only when the source changes.

use crate::collector::{
    Config, Entry, State, load_config, load_state, lock_archive, parse_seg, save_state,
};
use chrono::{DateTime, Datelike, Local};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One archived session that is past the retention period.
pub struct Expired {
    pub rel: String,
    keys: Vec<String>,
    files: Vec<PathBuf>,
    pub bytes: u64,
    /// Unix seconds of the last activity in the session.
    pub active: u64,
}

pub fn now() -> u64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs())
}

/// Every segment of one logical file, all generations.
fn files_of(c: &Config, rel: &str) -> Vec<PathBuf> {
    let path = c.out.join(rel);
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Vec::new();
    };
    let name = name.to_string_lossy();
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| {
            parse_seg(&e.file_name().to_string_lossy()).is_some_and(|(base, _, _)| base == name)
        })
        .map(|e| e.path())
        .collect()
}

fn newest_mtime(files: &[PathBuf]) -> Option<u64> {
    files
        .iter()
        .filter_map(|f| fs::metadata(f).ok()?.modified().ok())
        .filter_map(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .max()
}

/// Sessions whose last activity is older than the period. Changes nothing.
pub(crate) fn expired(c: &Config, st: &State, days: u32, now: u64) -> Vec<Expired> {
    let cutoff = now.saturating_sub(u64::from(days) * 86_400);
    let mut by_rel: BTreeMap<&str, Vec<(&String, &Entry)>> = BTreeMap::new();
    for (key, e) in st.seen.iter().filter(|(_, e)| !e.removed) {
        by_rel.entry(&e.rel).or_default().push((key, e));
    }
    by_rel
        .into_iter()
        .filter_map(|(rel, entries)| {
            let files = files_of(c, rel);
            // entries written before activity was recorded fall back to the archive's own age
            let fallback = newest_mtime(&files);
            let mut active = 0;
            for (_, e) in &entries {
                let at = if e.active > 0 { e.active } else { fallback? };
                active = active.max(at);
            }
            (active < cutoff).then(|| Expired {
                rel: rel.to_owned(),
                keys: entries.iter().map(|(k, _)| (*k).clone()).collect(),
                bytes: files
                    .iter()
                    .filter_map(|f| fs::metadata(f).ok())
                    .map(|m| m.len())
                    .sum(),
                files,
                active,
            })
        })
        .collect()
}

fn month(secs: u64) -> (i32, u32) {
    let t = DateTime::from_timestamp(i64::try_from(secs).unwrap_or(0), 0)
        .unwrap_or_default()
        .with_timezone(&Local);
    (t.year(), t.month())
}

fn date(secs: u64) -> String {
    DateTime::from_timestamp(i64::try_from(secs).unwrap_or(0), 0)
        .unwrap_or_default()
        .with_timezone(&Local)
        .format("%Y-%m-%d")
        .to_string()
}

/// Deletes the given sessions: index first, so a failure there leaves the archive whole.
fn remove(c: &Config, st: &mut State, list: &[Expired]) -> Result<(), String> {
    let keys: Vec<&str> = list
        .iter()
        .flat_map(|x| x.keys.iter().map(String::as_str))
        .collect();
    if !keys.is_empty() && crate::index::purge(c, &keys)? == crate::index::Purged::Dropped {
        println!(
            "search index deleted (encrypted, no RMS_DIALOGS_PASSPHRASE); rebuild it with `rms-memory dialogs index`"
        );
    }
    for x in list {
        for f in &x.files {
            match fs::remove_file(f) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", f.display())),
            }
        }
        remove_empty_parent(&c.out, &c.out.join(&x.rel));
        for key in &x.keys {
            if let Some(e) = st.seen.get_mut(key) {
                e.removed = true;
                e.len = 0;
                e.nseg = 0;
                e.hash.clear();
            }
        }
    }
    Ok(())
}

fn remove_empty_parent(root: &Path, file: &Path) {
    if let Some(dir) = file.parent()
        && dir != root
    {
        let _ = fs::remove_dir(dir); // fails while anything is left in it
    }
}

/// Removes what is past the period. Without `apply` it only reports.
pub(crate) fn run(c: &Config, days: u32, apply: bool, now: u64) -> Result<Vec<Expired>, String> {
    if days == 0 {
        return Err("retention period must be at least 1 day".into());
    }
    let _lock = lock_archive(c)?;
    let mut st = load_state(c);
    let list = expired(c, &st, days, now);
    if apply {
        remove(c, &mut st, &list)?;
        st.last_cleanup = now;
        save_state(c, &st)?;
    }
    Ok(list)
}

/// The automatic pass: once per calendar month, on the 1st or the first run after it. The very
/// first run only starts the clock, so turning retention on never deletes anything at once.
pub(crate) fn monthly(c: &Config, now: u64) -> Result<(), String> {
    if !c.retention_enabled || c.retention_days == 0 {
        return Ok(());
    }
    let last = {
        let _lock = lock_archive(c)?;
        let mut st = load_state(c);
        if st.last_cleanup == 0 {
            st.last_cleanup = now;
            save_state(c, &st)?;
            println!(
                "retention: sessions idle for {} days are removed on the 1st of each month (preview: `rms-memory dialogs cleanup`)",
                c.retention_days
            );
            return Ok(());
        }
        st.last_cleanup
    };
    if month(last) == month(now) {
        return Ok(());
    }
    let list = run(c, c.retention_days, true, now)?;
    println!(
        "retention: removed {} sessions idle for {} days",
        list.len(),
        c.retention_days
    );
    Ok(())
}

/// What a manual cleanup found (and, with `apply`, removed).
pub struct Summary {
    pub days: u32,
    pub sessions: Vec<Expired>,
    pub bytes: u64,
}

/// Manual cleanup for the CLI and the GUI: a dry run unless `apply`. `days` overrides the
/// configured period for this call. Works also when the automatic pass is off.
pub fn clean(cp: &Path, days: Option<u32>, apply: bool) -> Result<Summary, String> {
    let c = load_config(cp)?;
    let days = days.unwrap_or(c.retention_days);
    let sessions = run(&c, days, apply, now())?;
    let bytes = sessions.iter().map(|x| x.bytes).sum();
    Ok(Summary {
        days,
        sessions,
        bytes,
    })
}

/// `dialogs cleanup`
pub fn cleanup(cp: &Path, days: Option<u32>, apply: bool) -> Result<(), String> {
    let s = clean(cp, days, apply)?;
    for x in &s.sessions {
        println!(
            "{}  {}  {} KB",
            date(x.active),
            x.rel,
            x.bytes.div_ceil(1024)
        );
    }
    let mb = s.bytes as f64 / (1024.0 * 1024.0);
    let (n, days) = (s.sessions.len(), s.days);
    if apply {
        println!("removed {n} sessions ({mb:.1} MB) idle for more than {days} days");
    } else {
        println!(
            "{n} sessions ({mb:.1} MB) are idle for more than {days} days. Dry run, nothing deleted. Re-run with --apply."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collector::Mode;

    const DAY: u64 = 86_400;

    fn archive(dir: &Path) -> Config {
        Config {
            mode: Mode::Collect,
            out: dir.to_path_buf(),
            recipient: None,
            retention_enabled: true,
            retention_days: 30,
        }
    }

    fn add(c: &Config, st: &mut State, key: &str, rel: &str, active: u64) {
        let file = c.out.join(format!("{rel}.g0001.s0001"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"{}\n").unwrap();
        st.seen.insert(
            key.into(),
            Entry {
                sig: (3, active),
                len: 3,
                hash: "x".into(),
                generation: 1,
                nseg: 1,
                rel: rel.into(),
                active,
                removed: false,
            },
        );
    }

    fn setup(now: u64) -> (tempfile::TempDir, Config) {
        let tmp = tempfile::tempdir().unwrap();
        let c = archive(tmp.path());
        let mut st = State::default();
        add(&c, &mut st, "old", "codex/p/old.jsonl", now - 40 * DAY);
        add(&c, &mut st, "new", "codex/p/new.jsonl", now - DAY);
        save_state(&c, &st).unwrap();
        (tmp, c)
    }

    #[test]
    fn dry_run_lists_and_deletes_nothing() {
        let now = 1_800_000_000;
        let (tmp, c) = setup(now);
        let list = run(&c, 30, false, now).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].rel, "codex/p/old.jsonl");
        assert!(tmp.path().join("codex/p/old.jsonl.g0001.s0001").exists());
        assert!(!load_state(&c).seen["old"].removed);
    }

    #[test]
    fn apply_removes_only_expired_and_leaves_a_tombstone() {
        let now = 1_800_000_000;
        let (tmp, c) = setup(now);
        assert_eq!(run(&c, 30, true, now).unwrap().len(), 1);
        assert!(!tmp.path().join("codex/p/old.jsonl.g0001.s0001").exists());
        assert!(tmp.path().join("codex/p/new.jsonl.g0001.s0001").exists());
        let st = load_state(&c);
        assert!(st.seen["old"].removed);
        assert_eq!(st.seen["old"].sig, (3, now - 40 * DAY));
        assert!(run(&c, 30, true, now).unwrap().is_empty());
    }

    #[test]
    fn monthly_pass_starts_the_clock_then_runs_in_a_new_month() {
        let now = 1_800_000_000;
        let (tmp, c) = setup(now);
        let old = tmp.path().join("codex/p/old.jsonl.g0001.s0001");
        monthly(&c, now).unwrap();
        assert!(old.exists(), "first run only starts the clock");
        monthly(&c, now).unwrap();
        assert!(old.exists(), "same month");
        monthly(&c, now + 32 * DAY).unwrap();
        assert!(!old.exists());
    }

    #[test]
    fn switched_off_means_no_automatic_removal() {
        let now = 1_800_000_000;
        let (tmp, mut c) = setup(now);
        c.retention_enabled = false;
        monthly(&c, now).unwrap();
        monthly(&c, now + 70 * DAY).unwrap();
        assert!(tmp.path().join("codex/p/old.jsonl.g0001.s0001").exists());
    }

    #[test]
    fn cleanup_purges_the_search_index() {
        let now = 1_800_000_000;
        let (tmp, c) = setup(now);
        let cp = tmp.path().join("config.toml");
        crate::collector::save_config(&cp, &c).unwrap();
        let mut st = load_state(&c);
        let file = tmp.path().join("codex/p/old.jsonl.g0001.s0001");
        let line = br#"{"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"pineapple"}]}}
"#;
        fs::write(&file, line).unwrap();
        st.seen.get_mut("old").unwrap().len = line.len() as u64;
        save_state(&c, &st).unwrap();
        crate::index::update(&cp).unwrap();
        let find = || crate::index::search(&cp, "pineapple", None, None, 5).unwrap();
        assert_eq!(find().len(), 1);
        run(&c, 30, true, now).unwrap();
        assert!(find().is_empty());
        crate::index::update(&cp).unwrap();
        assert!(find().is_empty());
    }

    #[test]
    fn a_config_written_before_retention_keeps_loading_with_the_defaults() {
        let c: Config = toml::from_str("mode = \"collect\"\nout = \"/x\"\n").unwrap();
        assert!(c.retention_enabled);
        assert_eq!(c.retention_days, 30);
    }
}

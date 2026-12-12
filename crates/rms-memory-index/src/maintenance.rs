//! Index maintenance. LanceDB never removes old table versions on its own, so a
//! watched project grows without bound: every write adds a manifest, a
//! transaction file and often new data fragments. Compaction merges fragments
//! and pruning deletes versions nobody reads any more. Current rows are kept.

use anyhow::{Context, Result};
use lancedb::table::{CompactionOptions, Duration as LanceDuration, OptimizeAction};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Versions younger than this are kept: another process may still be reading them.
pub const DEFAULT_KEEP_HOURS: u64 = 1;
/// The automatic pass runs at most once per this interval for one index.
const AUTO_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const MARKER: &str = ".last_compaction";

/// What an index folder holds on disk. Gathered from file metadata only.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub total_bytes: u64,
    /// Version manifests, transaction and deletion files.
    pub history_bytes: u64,
    pub versions: u64,
    pub versions_older_than_keep: u64,
}

fn tables_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.extension().is_some_and(|x| x == "lance"))
        .collect()
}

/// Every index folder under `root` (`dbs/`), including per-model subfolders.
pub fn index_dirs(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
        if !tables_in(dir).is_empty() {
            out.push(dir.to_path_buf());
        }
        if depth == 0 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() && path.extension().is_none_or(|x| x != "lance") {
                walk(&path, depth - 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, 3, &mut out);
    out.sort();
    out
}

/// Space the file takes on disk. Hundreds of thousands of tiny manifests occupy far more
/// than their lengths add up to.
fn disk_bytes(meta: &std::fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.blocks() * 512
    }
    #[cfg(not(unix))]
    {
        meta.len()
    }
}

fn measure(path: &Path, history: bool, cutoff: SystemTime, usage: &mut Usage) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let name = entry.file_name();
        if meta.is_dir() {
            let is_history = history
                || matches!(
                    name.to_str(),
                    Some("_versions" | "_transactions" | "_deletions")
                );
            measure(&child, is_history, cutoff, usage);
            continue;
        }
        usage.total_bytes += disk_bytes(&meta);
        if history {
            usage.history_bytes += disk_bytes(&meta);
        }
        if child.extension().is_some_and(|x| x == "manifest")
            && path.file_name().is_some_and(|d| d == "_versions")
        {
            usage.versions += 1;
            if meta.modified().is_ok_and(|m| m < cutoff) {
                usage.versions_older_than_keep += 1;
            }
        }
    }
}

/// Disk usage of one index folder's tables. Changes nothing.
pub fn usage(dir: &Path, keep_hours: u64) -> Usage {
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(keep_hours.saturating_mul(3600)))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let mut out = Usage::default();
    for table in tables_in(dir) {
        measure(&table, false, cutoff, &mut out);
    }
    out
}

/// Compacts and prunes every table of one index folder. The caller holds the
/// folder's [`crate::index_lock::IndexLock`].
pub async fn compact_locked(dir: &Path, keep_hours: u64) -> Result<()> {
    let db = lancedb::connect(&dir.to_string_lossy())
        .execute()
        .await
        .context("Failed to connect to LanceDB")?;
    let keep = LanceDuration::try_hours(i64::try_from(keep_hours).unwrap_or(i64::MAX))
        .context("keep-hours is out of range")?;
    let mut failures = Vec::new();
    for name in db.table_names().execute().await? {
        let result: Result<()> = async {
            let table = db.open_table(&name).execute().await?;
            table
                .optimize(OptimizeAction::Compact {
                    options: CompactionOptions::default(),
                    remap_options: None,
                })
                .await?;
            table
                .optimize(OptimizeAction::Prune {
                    older_than: Some(keep),
                    delete_unverified: Some(false),
                    error_if_tagged_old_versions: Some(false),
                })
                .await?;
            Ok(())
        }
        .await;
        if let Err(error) = result {
            failures.push(format!("{name}: {error:#}"));
        }
    }
    if failures.is_empty() {
        std::fs::write(dir.join(MARKER), chrono::Utc::now().to_rfc3339())?;
        Ok(())
    } else {
        anyhow::bail!("compaction failed for {}", failures.join("; "))
    }
}

fn due(dir: &Path) -> bool {
    std::fs::metadata(dir.join(MARKER))
        .and_then(|m| m.modified())
        .map_or(true, |at| {
            at.elapsed().is_ok_and(|age| age >= AUTO_INTERVAL)
        })
}

/// Daily pass run after indexing, while the index lock is still held. A failure
/// is logged and never fails the indexing that triggered it.
/// `RMS_MEMORY_NO_COMPACT=1` switches it off.
pub async fn auto_compact_locked(dir: &str) {
    if std::env::var_os("RMS_MEMORY_NO_COMPACT").is_some_and(|v| v == "1") {
        return;
    }
    let dir = Path::new(dir);
    if !due(dir) {
        return;
    }
    if let Err(error) = compact_locked(dir, DEFAULT_KEEP_HOURS).await {
        tracing::warn!("Index compaction skipped: {error:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lancedb::arrow::arrow_array::{Int32Array, RecordBatch};
    use lancedb::arrow::arrow_schema::{DataType, Field, Schema};
    use std::sync::Arc;

    fn batch(value: i32) -> RecordBatch {
        let schema = Arc::new(Schema::new(vec![Field::new("n", DataType::Int32, false)]));
        RecordBatch::try_new(schema, vec![Arc::new(Int32Array::from(vec![value]))]).unwrap()
    }

    #[tokio::test]
    async fn compaction_drops_history_and_keeps_current_rows() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("hash");
        let db = lancedb::connect(&dir.to_string_lossy())
            .execute()
            .await
            .unwrap();
        let table = db.create_table("t", batch(0)).execute().await.unwrap();
        for i in 1..20 {
            table.add(batch(i)).execute().await.unwrap();
        }
        table.delete("n < 5").await.unwrap();
        assert_eq!(index_dirs(tmp.path()), vec![dir.clone()]);
        let before = usage(&dir, 0);
        assert!(before.versions >= 20);

        compact_locked(&dir, 0).await.unwrap();

        let after = usage(&dir, 0);
        assert!(after.versions < before.versions, "{after:?} {before:?}");
        assert!(after.total_bytes < before.total_bytes);
        let table = db.open_table("t").execute().await.unwrap();
        assert_eq!(table.count_rows(None).await.unwrap(), 15);
        assert!(!due(&dir), "the marker stops a second pass the same day");
    }

    #[tokio::test]
    async fn recent_versions_survive_the_keep_window() {
        let tmp = tempfile::tempdir().unwrap();
        let db = lancedb::connect(&tmp.path().to_string_lossy())
            .execute()
            .await
            .unwrap();
        let table = db.create_table("t", batch(0)).execute().await.unwrap();
        for i in 1..5 {
            table.add(batch(i)).execute().await.unwrap();
        }
        let before = usage(tmp.path(), 1);
        assert_eq!(before.versions_older_than_keep, 0);
        compact_locked(tmp.path(), 1).await.unwrap();
        assert!(usage(tmp.path(), 1).versions >= before.versions);
    }
}

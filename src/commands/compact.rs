use anyhow::Result;
use clap::Args;
use rms_memory_index::{index_lock, maintenance};

#[derive(Debug, Args)]
pub struct CompactArgs {
    /// Rewrite the indexes. Without this only the current sizes are shown.
    #[arg(long)]
    pub apply: bool,
    /// Keep index versions younger than this many hours
    #[arg(long, default_value_t = maintenance::DEFAULT_KEEP_HOURS)]
    pub keep_hours: u64,
}

fn mib(bytes: u64) -> String {
    format!("{:.0} MB", bytes as f64 / (1024.0 * 1024.0))
}

impl CompactArgs {
    pub async fn run(&self, _scope: Option<String>) -> Result<()> {
        let root = rms_memory_core::workspace::base_dir().join("dbs");
        let dirs = maintenance::index_dirs(&root);
        let (mut before_total, mut after_total, mut failed) = (0, 0, 0);
        for dir in &dirs {
            let name = dir.strip_prefix(&root).unwrap_or(dir).display().to_string();
            let short: String = name.chars().take(16).collect();
            let before = maintenance::usage(dir, self.keep_hours);
            before_total += before.total_bytes;
            println!(
                "{short}: {} total, {} history, {} versions ({} older than {} h)",
                mib(before.total_bytes),
                mib(before.history_bytes),
                before.versions,
                before.versions_older_than_keep,
                self.keep_hours
            );
            if !self.apply {
                continue;
            }
            let Some(_lock) = index_lock::try_acquire(&dir.to_string_lossy())? else {
                println!("  busy: another process is indexing it, skipped");
                after_total += before.total_bytes;
                continue;
            };
            if let Err(error) = maintenance::compact_locked(dir, self.keep_hours).await {
                println!("  {error:#}");
                failed += 1;
            }
            let after = maintenance::usage(dir, self.keep_hours);
            after_total += after.total_bytes;
            println!("  now {}", mib(after.total_bytes));
        }
        if !self.apply {
            println!(
                "\n{} indexes, {}. Dry run, nothing changed. Re-run with --apply to remove old versions and merge fragments.",
                dirs.len(),
                mib(before_total)
            );
            return Ok(());
        }
        println!("\n{} -> {}", mib(before_total), mib(after_total));
        if failed > 0 {
            anyhow::bail!("{failed} indexes were not compacted");
        }
        Ok(())
    }
}

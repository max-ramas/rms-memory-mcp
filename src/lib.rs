#![recursion_limit = "512"]
/// RMS Memory MCP Server
///
/// This is the umbrella library for RMS Memory. Its re-exports preserve the
/// original `rms_memory_mcp::<module>` API while implementation lives in
/// focused workspace crates.
/// Workspace crates (core / index / vault / cli) live under `crates/`; this
/// package remains the crates.io umbrella with stable `rms_memory_mcp::<mod>` paths.
// Public API
pub use rms_memory_core::{
    audit, config_manager, document, frontmatter, git_context, link, path_policy, workspace,
};
/// The local dialogs archive: settings and cleanup for the GUI.
pub use rms_memory_dialogs::{collector as dialogs_collector, retention as dialogs_retention};
pub use rms_memory_index::{
    code_indexer, code_parser, embedding, eval, file_history, graph, graph_store, index_lock,
    indexer, jobs, maintenance, retrieval, semantic_graph, store, vault_graph, wiki,
};
pub use rms_memory_vault::{
    document_service, import, obsidian_import, project_migrate, project_service, prune,
};

pub mod tools;

#[doc(hidden)]
pub mod companion_status;
#[doc(hidden)]
pub mod doctor;

/// In-process `rms-memory --help` text for Wiki `self_cli_help` sources.
/// Prefer this over shelling out so GUI / library hosts work without a PATH binary.
pub fn render_cli_help(subcommand: &str) -> String {
    use clap::CommandFactory;
    let mut app = cli::Cli::command();
    if subcommand.is_empty() {
        return app.render_help().to_string();
    }
    let parts: Vec<&str> = subcommand.split_whitespace().collect();
    for part in &parts[..parts.len().saturating_sub(1)] {
        if let Some(cmd) = app.find_subcommand(part) {
            app = cmd.clone();
        }
    }
    if let Some(cmd) = app.find_subcommand(parts.last().unwrap_or(&"")) {
        cmd.clone().render_help().to_string()
    } else {
        app.render_help().to_string()
    }
}

// Internal modules (hidden from docs.rs but available to the binary)
#[doc(hidden)]
pub mod cli;
pub mod code_layer;
#[doc(hidden)]
pub mod commands;
pub mod gui_install;
#[doc(hidden)]
pub mod http_transport;
#[doc(hidden)]
pub mod installer;
#[doc(hidden)]
pub mod mcp_server;
pub mod patterns;
pub mod reminders;
#[doc(hidden)]
pub mod rules_injector;
pub mod tips;
pub mod tool_stats;
#[doc(hidden)]
pub mod update_check;
pub mod updater;

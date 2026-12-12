use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "rms-memory",
    version = env!("CARGO_PKG_VERSION"),
    about = "RMS Memory MCP Server",
    after_help = "Status: run `rms-memory features` for live GUI/AI detection and the capability catalog.\nMCP core (search, write, durable graph, checkpoints) is never paywalled; GUI/AI tags are informational only."
)]
pub struct Cli {
    /// Override the scope identifier (path, thread ID, project name, etc.)
    #[arg(long, short = 's', global = true)]
    pub scope: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Manage global configuration
    Config(crate::commands::config::ConfigArgs),
    /// Initialize local project in the global registry manually
    Init(crate::commands::init::InitArgs),
    /// Re-inject managed RMS Memory rule blocks (with concrete `project` key)
    InjectRules(crate::commands::inject_rules::InjectRulesArgs),
    /// Import existing documentation into the Vault
    Import(crate::commands::simple::ImportArgs),
    /// Serve the MCP server (stdio, or Streamable HTTP on 127.0.0.1 with --http)
    Serve(crate::commands::simple::ServeArgs),
    /// Manually trigger a full reindex of the workspace
    Reindex(crate::commands::simple::ReindexArgs),
    /// Diagnose workspace issues (missing IDs, orphans, broken links)
    Doctor(crate::commands::simple::DoctorArgs),
    /// Install the MCP server into discovered IDEs
    Install(crate::commands::simple::InstallArgs),
    /// Uninstall the MCP server from discovered IDEs
    Uninstall(crate::commands::simple::UninstallArgs),
    /// Garbage collection: delete orphaned indices
    Gc(crate::commands::gc::GcArgs),
    /// Remove old index versions and merge fragments to free disk space (dry-run by default)
    Compact(crate::commands::compact::CompactArgs),
    /// Archive old superseded vault notes under artifacts/pruned/ (dry-run by default)
    Prune(crate::commands::prune::PruneArgs),
    /// Derived code_path file→commit history cache (see rms_file_history)
    FileHistory(crate::commands::file_history::FileHistoryArgs),
    /// Process an editor-agnostic continuity hook event (session_start, pre_compact, session_stop)
    Hook(crate::commands::hook::HookArgs),
    /// Incremental sync of the current vault
    Sync(crate::commands::simple::SyncArgs),
    /// Tail the internal server log
    Log(crate::commands::simple::LogArgs),
    /// Export the current vault to llms.txt
    ExportLlms(crate::commands::simple::ExportLlmsArgs),
    /// Generate wiki context packs from vault and code index
    Wiki {
        #[command(subcommand)]
        command: crate::commands::wiki::WikiCommands,
    },
    /// List, locate, and remove registered projects
    Projects {
        #[command(subcommand)]
        command: crate::commands::projects::ProjectsCommands,
    },
    /// Check for and install a newer MCP binary from the RMS update center
    Update(crate::commands::update::UpdateArgs),
    /// Install the optional desktop GUI (14-day trial) from the update server, or open it
    Gui(crate::commands::gui::GuiArgs),
    /// Show how many characters each tool returned to agents (local usage statistics)
    Stats(crate::commands::stats::StatsArgs),
    /// Show companion GUI/AI status and capability catalog (soft labels only)
    Features(crate::commands::features::FeaturesArgs),
    /// Query/mutate the durable knowledge graph (MCP-first; same actions as rms_graph)
    Graph(crate::commands::graph::GraphArgs),
    /// Collect AI-assistant dialogs from local caches into an (optionally encrypted) archive
    Dialogs(crate::commands::dialogs::DialogsArgs),
    /// Choose the embedding model and measure retrieval quality on your vault
    Embedding {
        #[command(subcommand)]
        command: crate::commands::embedding::EmbeddingCommands,
    },
}

impl Cli {
    pub async fn execute() -> Result<()> {
        maybe_print_help_status_banner();
        let cli = Cli::parse();
        let scope = cli.scope.clone();
        match &cli.command {
            Commands::Config(args) => args.run(scope).await,
            Commands::Init(args) => args.run(scope).await,
            Commands::InjectRules(args) => args.run(scope).await,
            Commands::Import(args) => args.run(scope).await,
            Commands::Serve(args) => args.run(scope).await,
            Commands::Reindex(args) => args.run(scope).await,
            Commands::Doctor(args) => args.run(scope).await,
            Commands::Install(args) => args.run(scope).await,
            Commands::Uninstall(args) => args.run(scope).await,
            Commands::Gc(args) => args.run(scope).await,
            Commands::Compact(args) => args.run(scope).await,
            Commands::Prune(args) => args.run(scope).await,
            Commands::FileHistory(args) => args.run(scope).await,
            Commands::Hook(args) => args.run(),
            Commands::Sync(args) => args.run(scope).await,
            Commands::Log(args) => args.run(scope).await,
            Commands::ExportLlms(args) => args.run(scope).await,
            Commands::Wiki { command } => command.run(scope).await,
            Commands::Projects { command } => Ok(command.run()?),
            Commands::Update(args) => args.run(scope).await,
            Commands::Gui(args) => args.run(scope).await,
            Commands::Stats(args) => args.run(scope).await,
            Commands::Features(args) => args.run(scope).await,
            Commands::Graph(args) => args.run(scope).await,
            Commands::Dialogs(args) => args.run(scope).await,
            Commands::Embedding { command } => command.run(scope).await,
        }
    }
}

/// Print the live companion status banner before clap root help.
fn maybe_print_help_status_banner() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has_help = args
        .iter()
        .any(|a| a == "--help" || a == "-h" || a == "help");
    if !has_help {
        return;
    }
    const SUBCOMMANDS: &[&str] = &[
        "config",
        "init",
        "inject-rules",
        "import",
        "serve",
        "reindex",
        "doctor",
        "install",
        "uninstall",
        "gc",
        "compact",
        "prune",
        "file-history",
        "hook",
        "sync",
        "log",
        "export-llms",
        "wiki",
        "graph",
        "features",
        "update",
        "gui",
        "stats",
        "dialogs",
    ];
    if args.iter().any(|a| SUBCOMMANDS.contains(&a.as_str())) {
        return;
    }
    print!(
        "{}",
        crate::companion_status::format_status_banner(&crate::companion_status::detect())
    );
    println!();
}

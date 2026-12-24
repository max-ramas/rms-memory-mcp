# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [1.7.1] - 2026-12-25

### Added
- **RMS Memory GUI 1.7.1 — Agents on Linux (preliminary).** Each worker is sandboxed with `bubblewrap` and has its own network through `pasta`; install the `bubblewrap` (0.8 or newer) and `passt` packages. Tested with stand-in CLIs only, not yet with real vendor sign-ins; Antigravity may not work. Ubuntu 24.04 needs unprivileged user namespaces to be allowed.

### Fixed
- **GUI:** each agent CLI is looked for in its usual install places (official installer, Homebrew, the vendor's app). `AGENT_HUB_<NAME>` points at any other place.
- **GUI:** the Agent and Model lists use the app's standard drop-down style.

### Changed
- **GUI:** model lists come from the CLIs themselves (Codex, Grok, Antigravity; refreshed daily). Claude defaults to `claude-sonnet-5-6` and also offers `sonnet`, `opus` and `haiku`.

The MCP server itself is unchanged; the version keeps both on the same number.

## [1.7.0] - 2026-12-24

### Added
- **RMS Memory GUI 1.7.0 — Agents (RMS Agent Hub), macOS.** Your AI agent can hand work to Claude, Codex, Grok, Antigravity and DeepSeek Harness on the same Mac, using the subscriptions you already have; each worker is sandboxed inside one project folder. Part of the paid GUI (trial or licence). The MCP server itself is unchanged and stays free and standalone.

### Docs
- README and GUI-README describe Agents; the version keeps the MCP server and the GUI on the same number.

## [1.6.1] - 2026-12-17

### Fixed
- **Claude Code auto-install:** `rms-memory install` now registers the standalone server through `claude mcp add --scope user`, independently of Claude Desktop. It discovers the Claude Code CLI even when installed in `~/.local/bin`, skips an identical user-scoped entry on repeat runs, refuses to overwrite a different entry, and removes the managed entry with `rms-memory uninstall`.

### Docs
- README and GUI-README brought up to date: dialogs tools and retention, command options, supported clients, build requirements.

## [1.6.0] - 2026-12-13

### Added
- **`rms-memory compact`.** LanceDB never removes old table versions, so the indexes of watched projects can grow by gigabytes. The command shows the sizes (dry run); `--apply` merges fragments and removes versions older than an hour. Current rows and your notes are untouched. It never runs by itself.
- **Retention for `rms-memory dialogs`.** Archived sessions with no activity for 30 days are removed from the archive and the search index on the 1st of each month (or the first collector run after it). On by default; the first run only starts the clock. `dialogs retention --on|--off --days N` changes it, `dialogs cleanup` is a dry run and `dialogs cleanup --apply` removes now. Notes, rules and the files the AI tools keep themselves are never touched.

## [1.5.2] - 2026-12-04

### Security
- `rms-memory dialogs`: archive files, the key file and config are written owner-only (0600/0700) and fsynced; the temporary SQLite snapshot is kept in a private directory; session paths are validated by path component; no more panics on a missing home directory.

### Changed
- Every release now carries the latest GUI installers and `latest.json` (a CI step copies them from the newest earlier release that has them), so the GUI download and the GUI updater always work.
- Supply-chain audit fixes: updated `url`, `libsais-rs`, `pin-project-lite`; unfixable advisories are ignored with a review date.

## [1.5.1] - 2026-11-10

### Added
- **Added DeepSeek Harness support.** `rms-memory install` registers the MCP server in the DeepSeek Harness desktop profile (`~/.dsh/profiles/desktop/cordis.patch.yml`); the entry is idempotent, follows a moved binary, keeps a `.bak` copy and is removed by `rms-memory uninstall`. The tools appear as `mcp__rms-memory__*` after a restart.
- **`rms-memory dialogs` reads DeepSeek Harness sessions** (`~/.dsh/sessions/**/session.v4.jsonl.zstd`): your messages and the assistant's answers are archived and searchable (tool name `deepseek-harness`); runtime context, reasoning and tool calls stay out, and the credentials file in `~/.dsh` is never read.

- **Rules for sandboxed harnesses:** the managed block that `rms-memory init` / `inject-rules` writes into `AGENTS.md` (and the other general rule files) now names the per-client tool names (`mcp__rms-memory__rms_*` in DeepSeek Harness) and forbids calling the `rms-memory` CLI through a shell tool.

### Notes
- The agent's sandbox does not allow writing to `~/.rms-memory`, so memory must be written through the MCP tools, not the CLI.

## [1.5.0] - 2026-11-09

### Added
- **`rms-memory dialogs`:** an optional, local archive of your AI-assistant dialogs. It copies the session files that Claude Code, Codex, Antigravity, OpenCode, Cursor and Zed already keep on your disk (OpenCode, Cursor and Zed as readable JSON exports) into one folder tree; it does not intercept traffic or touch the tools. Credential stores (OpenCode accounts, Cursor settings, Gemini OAuth) are never read. Optional age encryption with a passphrase-protected key, append-only segments with generations, `verify --deep`, and `restore` (back to the original tool locations, never overwriting). `collect --index` builds a full-text index of user and assistant turns only (encrypted with the archive), used by `dialogs search` and `dialogs session`. In `collect-and-serve` mode only, the MCP server also offers `rms_dialogs_search` and `rms_dialogs_read`; in any other mode those tools do not exist. Off by default; nothing is collected until you run `dialogs init`.

### Changed
- **macOS binary and installer are signed and notarized:** the `rms-memory` binary is signed with an Apple Developer ID Application certificate (hardened runtime) and notarized by Apple; the `.pkg` installer is signed with a Developer ID Installer certificate, notarized and stapled. macOS no longer asks to confirm the installer on first open. Windows builds are not code-signed yet.

## [1.4.3] - 2026-11-07

### Fixed
- **Linux x64 binary, `.deb` and `.rpm` did not start on Debian 13, Ubuntu 24.04 and older (`GLIBC_2.43 not found`):** releases 1.4.0-1.4.2 were built on the newest CI image, whose glibc is newer than most systems have. The Linux x64 release is now built on Ubuntu 24.04 (like the ARM one), and the release job fails if the binary needs glibc newer than 2.39. Linux ARM and macOS/Windows builds were not affected.

## [1.4.2] - 2026-11-07

### Fixed
- **Memory after the embedding model is released (Linux):** on glibc the memory freed when the idle server drops the model stayed resident (about 700 MB of a ~1.1 GB process, measured with 269 notes), because glibc keeps freed heap pages. The server now hands those pages back (`malloc_trim`) right after loading and after releasing the model; on a real Linux release build the idle process now drops to about 100 MB after the model is released (was about 700 MB), and the loaded and peak size are about a quarter lower. No change on macOS and Windows. Reported in an issue; per-search growth was measured and is a warm-up plateau, not a leak.

## [1.4.1] - 2026-11-05

### Added
- **Native installers:** a macOS `.pkg` (installs `rms-memory` into `/usr/local/bin`) and a Windows `.msi` (installs to Program Files and adds the folder to the system PATH), built in the existing macOS and Windows release jobs; both were installed and removed on real runners before release. The `.deb` and `.rpm` packages are now listed in the update-center manifest too, so every format has a permanent `update.rms-ds.com/get/rms-memory-mcp/<format>` link. The macOS and Windows installers are not code-signed yet.
- **Privacy promise** at the top of the README (and `GUI-README.md`): what the MCP and the GUI send over the network, from an audit of the code.
- **`rms-memory gui`:** installs the optional desktop GUI from the RMS update server and opens it (or just opens it when it is installed). The installer comes through the same trust chain as `rms-memory update`: signed manifest, size and sha256 checked while streaming, nothing opened on a mismatch. macOS: the app is copied from the disk image into `/Applications` (or `~/Applications`); Windows: the verified installer is started; Linux: the AppImage goes to `~/.local/bin/rms-memory-gui`. `--download-only`, `--no-open`, `--yes`, `--json`. Downloads are labelled `src=cli` so the update server counts them apart from the README and the in-app updater.
- **After `rms-memory init` (also `--full`) the CLI offers to install the GUI right away** ("For your convenience…", default answer No): asked at most once per 7 days, only in an interactive terminal, never when the GUI is installed; a failed install is reported and never fails `init`.
- **A rare GUI hint** after `rms-memory install` and `rms-memory update`: at most once per 7 days, only in an interactive terminal, never in `--json` output or once the GUI is installed; `RMS_MEMORY_NO_TIPS=1` turns it off.
- **`rms-memory init` ends with a quiet one-line reminder** when the GUI is not installed and no install question was asked in that run: "Install the GUI to use every feature (visual graph, editor, reminders, AI): rms-memory gui". Printed every time to stderr in an interactive terminal; never with the GUI installed or `RMS_MEMORY_NO_TIPS=1`.

### Fixed
- The package published to crates.io no longer loses `#![recursion_limit]` when the workspace is flattened (the 1.4.0 crates.io publish failed on it); the Test workflow now checks that crate-level attributes survive, and the manual crates.io publish runs on a GitHub-hosted runner.

### Changed
- `rms-memory features` and the help banner point at `rms-memory gui` instead of a releases URL, list the reminders page and the code-index view as GUI features, and say plainly that everything without a tag is the full MCP/CLI while tagged features are managed only in the GUI.

## [1.4.0] - 2026-11-05

### Added
- **Download section in the README** with permanent "latest" links to the RMS update server for every platform (MCP and the optional GUI). Downloads from the built-in updater and the install scripts are labelled (`src=app`, `src=installer`) so the update server can count them apart from README links.
- Code layer: `rms_code_search` / `rms_search` (`corpus: code|all`) report `code_index` (`fresh`, `stale` with the number of changed files, or `not_indexed` with the exact command to enable it), and attach `related_notes` per file: the decisions and patterns that mention that file or symbol, flagged `code_changed_since_note` when the code is newer than the note. `include_notes: false` turns it off. `rms_file_history` returns the same `related_notes`. See `docs/code-layer.md`.
- `rms_graph` neighbors show how many edges are unconfirmed name-based hints; neighbors attached to search hits now carry `resolution` and `confidence`.
- Pattern staleness check says where a missing symbol went (`git grep`), so a move or rename is told apart from a deletion.
- `rms-memory doctor` reports the code index state.
- **`rms-memory update`:** checks the RMS update center (`update.rms-ds.com`) and installs a newer binary. The release manifest signature (minisign) and the archive checksum are verified before anything runs; the new binary must report the expected version before it replaces the old one; the previous binary is kept (`--rollback`). Package-manager installs (brew, cargo, .deb) are left to their package manager unless `--force`. Also `--check`, `--yes`, `--json`.
- **Install scripts use the update center:** `install.sh` / `install.ps1` download from `update.rms-ds.com` (sha256 from the signed manifest, signature checked when `minisign` is installed) and fall back to GitHub Releases.
- **Release workflow publishes `release.json` + signature** for the update center when the `RELEASE_SIGNING_KEY` secret is set (skipped with a warning otherwise).
- **Reminders (`rms_remind`):** tell the agent "remind me to call Viktor Petrovich tomorrow at 12"; tool responses then carry a notice about 30/20/10/5 minutes before and when due, which the agent relays. Stored in `~/.rms-memory/reminders.json`; windows are read from `reminder-settings.json` (editable in the GUI).
- **Token economy:**
  - `rms-memory stats [--days N] [--json] [--reset]` shows how many characters each tool and `tools/list` returned to agents. Recorded locally in `~/.rms-memory/tool-stats.jsonl` (tool name, project key, size; never queries, paths or content); `RMS_MEMORY_NO_STATS=1` turns it off.
  - `rms_read` accepts `outline` (headings with sizes), `heading` (one section), `max_chars`/`offset` (window) and `if_hash` (short "unchanged" reply when the note is the version you already read). The reply carries `content_hash` in `structuredContent`. Without options the whole note is returned as before.
  - `rms_search` drops heading-only chunks when the same note has a substantive hit (otherwise keeps the pointer without repeating the heading) and accepts `snippet_chars` for a cheap first pass.
  - Slightly shorter tool descriptions (`tools/list` ~19.5k -> ~18.9k characters, which also absorbs the new `rms_remind` tool and parameters).
- **Agent protocol:** `rms_system_instructions` now explains reminders (`rms_remind`, relaying `[RMS reminder]` blocks, listing at session start) and serving only `verified-in-runtime` patterns.
- **Pattern status filter and staleness check:** `rms_search` accepts `pattern_status` (default `verified-in-runtime`: unproven `patterns/` notes are hidden); `rms-memory doctor` check 9 reports patterns whose `refs` point at missing files, renamed symbols or code changed since the recorded commit.
- **Pattern notes convention (`patterns/`):** frontmatter schema and template (`docs/patterns.md`, `templates/patterns/`). No server code.

### Security
- `pulldown-cmark` 0.13.6 (RUSTSEC-2026-0433, quadratic parsing of nested image wikilinks).

### Changed
- Structured tool responses (`rms_graph`, `rms_doctor`, `rms_overview`, checkpoints) send compact JSON text instead of pretty-printed: 25-35% fewer characters, same content (`structuredContent` is unchanged).
- `rms-memory doctor` checks the update center first (signed manifest), GitHub as fallback, and recommends `rms-memory update`.

## [1.3.2] - 2026-10-28

### Fixed
- **`rms_checkpoint_query` rejected by strict MCP clients:** the tool's `structuredContent` was a bare JSON array of checkpoints, but the MCP specification requires an object, so clients like opencode failed with "expected record, received array". The list is now returned under a `checkpoints` key; plain-text clients see the same output.

## [1.3.1] - 2026-10-15

### Fixed
- **Desktop GUI in-app updates:** since 1.1.2 the release page had no updater manifest (`latest.json`), so the GUI's About → Install never offered an update. GUI releases now attach a signed manifest for macOS, Windows (NSIS and MSI) and Linux (AppImage, deb, rpm), with every signature checked against the key built into the app before publishing. Installations of GUI 1.3.0 can install 1.3.1 from About.
- **GUI AppImage updater signature:** the AppImage was repacked to fix its launcher permissions after it had been signed, so the published `.sig` did not match it. It is now signed after the repair.

### Changed
- MCP and companion GUI release versions are aligned at **1.3.1**.

## [1.3.0] - 2026-10-13

### Added
- **Credential refusal in memory writes:** `rms_write` (`content`, `source`), `rms_checkpoint_save` (`goal`, `pending`) and `rms_checkpoint_done` (`summary`) refuse text containing a known credential format — AWS access key ids, GitHub / GitLab / Slack / npm tokens, OpenAI and Anthropic keys, Stripe live keys, Google API keys, PEM private keys. The error names the kind and line (`github_token (line 2)`), never the value; nothing is masked silently. Prefix-based only; GUI editor edits, direct disk edits, import and sync are not checked, and secrets already in a vault's git history are not removed (see SECURITY.md).
- **Doctor check 8 — credentials in notes:** CLI `doctor`, MCP `rms_doctor` and the GUI doctor report notes that already contain such credentials (kind and line only). Report only; nothing is rewritten.
- **Update notices:** `doctor` checks the latest GitHub release at most once a day (cached in `~/.rms-memory/update-check.json`; `RMS_MEMORY_NO_UPDATE_CHECK=1` or `CI` disables it) and prints the upgrade command for the way the binary was installed. MCP `initialize` repeats a cached notice in `instructions` without any network request. Doctor also warns when the running MCP server binary was replaced or removed on disk and needs a restart. There is no self-update command.
- **Obsidian vaults, read-only:** `rms-memory projects attach-obsidian <PATH> [--key KEY]` registers an existing Obsidian vault in place. It is indexed and searchable, but RMS Memory never creates, edits, moves or deletes files in it: `rms_write`, checkpoints, prune, `ensure_id`, `init`, `inject-rules`, `doctor --repair-frontmatter` / `--stamp-project` and the GUI's restore, export and new-folder actions refuse; hooks skip. A vault inside or around a read-only vault is protected the same way. Removing the project only drops its registration, and the index lives outside the vault as usual. To copy instead, `rms-memory import --obsidian <DIR> [--into obsidian] [--dry-run] [--json]` copies notes, attachments and folder structure into the project vault; the source is only read, `.obsidian/` and `.trash/` are skipped, existing files are never overwritten and nothing is written through a symlinked folder.
- **Obsidian links everywhere:** the graph, the index and doctor resolve `[[Note]]`, `[[folder/Note|label]]`, `[[Note#Heading]]` and `![[image.png]]` by vault path, note name or frontmatter `aliases`, the way Obsidian does, alongside CommonMark `[text](path.md)` links.
- **Index freshness:** `rms_overview` and `doctor` report how far the vault index lags behind the Markdown files on disk (modified, new and removed files) without changing either.
- **Git context:** `rms_overview` shows the code repository's branch, HEAD, ahead/behind and changed file names (at most 50; diff contents are never read). `rms_checkpoint_save` records `git_branch` / `git_head`, and `rms_checkpoint_load` shows them.
- **Code index: C#, PHP, Kotlin, SQL, HTML and CSS.** New Tree-sitter adapters (`csharp`, `php`, `kotlin`, `sql`, `html`, `css` in `code_languages`). SQL indexes `CREATE TABLE / VIEW / TYPE / FUNCTION / PROCEDURE / TRIGGER`; HTML indexes inline JavaScript `<script>` blocks (mapped back to the `.html` file) and elements with an `id`; CSS indexes rule sets by selector and `@keyframes`, including rules nested in `@media`.
- **MCP resources and prompts:** read-only resources `rms://<project>/overview`, `rms://<project>/instructions`, `rms://<project>/checkpoint/<name>` and `rms://<project>/note/<path>`, plus prompts `session_start`, `save_progress` and `record_decision` for clients that support them.
- **Memory hygiene:** MCP `rms_hygiene` reports consolidation candidates without editing anything: near-duplicate notes (embedding similarity confirmed by shared word 3-grams), checkpoints untouched for 14+ days and session notes older than 90 days. Doctor also lists stale checkpoints.
- **`rms-memory serve --http [--port 7337]`:** MCP Streamable HTTP for local clients on `127.0.0.1` only, endpoint `/mcp`. Every request needs `Authorization: Bearer <token>`; the token is generated on first use in `~/.rms-memory/http-token` (mode 0600). Host and Origin headers must be loopback names (DNS-rebinding protection), each `Mcp-Session-Id` gets its own server state (at most 8 sessions, idle ones dropped after an hour; a session in the middle of a request is never dropped, a new client is asked to retry instead), bodies are capped at 1 MiB, batches and open connections are limited, slow request headers time out, and responses are plain JSON. HTTP sessions never bind to the folder the server was started in; clients name their project through `roots` or the `project` argument. `initialize` negotiates protocol versions `2025-06-18`, `2025-03-26` and `2024-11-05`.
- **Embedding model choice:** `rms-memory embedding list` shows the bundled models (`multilingual-e5-small` stays the default; also e5 base/large, `bge-m3`, `paraphrase-multilingual-mpnet`, `embeddinggemma-300m`, `bge-small-en`, `nomic-embed-text-v1.5`) and `rms-memory embedding use <id>` switches to one, or to a local Ollama model with `ollama:<model>` (loopback URL only, no proxy or redirects, dimension probed on `use`). Each model keeps its own index, so switching back is instant; the next sync builds the new one, and running MCP servers must be restarted. Graph edge overrides and file history belong to each model's index, so they do not carry over to a different model. CLI `doctor` and MCP `rms_doctor` print the model in use and report an invalid configuration as an issue; `RMS_MEMORY_EMBEDDING_MODEL` overrides the config (`embedding use` warns when it is set).
- **Retrieval eval:** `rms-memory embedding eval [--models a,b] [--queries file.jsonl] [--k 5] [--show-misses] [--json]` scores hit@1, hit@k and MRR on the project's own vault, for embeddings alone and for hybrid search. Without a query file each note's first heading becomes its query (`--write-queries` saves them for editing). An existing index for the model is reused; otherwise a scratch index is built and removed (one left by an interrupted run is removed later). Ollama models are probed for their own vector size.
- **Doctor check — full-text coverage:** CLI `doctor` and MCP `rms_doctor` report when the vault's full-text index covers only part of the table (for example after a 1.2.x sync or reindex over the same index) and say to run `rms-memory sync`, which also builds a missing full-text index. While a sync is running the gap is shown as a note, not an issue.

### Fixed
- **`projects migrate` dropped frontmatter keys:** rewriting `project` / `link` re-serialized only the known fields, losing `tags`, `aliases` and other keys and writing `null`s. It now edits the YAML mapping in place.
- **Vault full-text search ignored most notes:** a full reindex built the full-text index on an empty table and sync never added new rows to it, so keyword search scanned unindexed rows, missed terms and returned hits without BM25 order. The index is now built after the insert and new rows are folded in on every sync; existing vaults are repaired on their next sync. Running a 1.2.x binary over the same index breaks it again: after that, run `rms-memory sync` with 1.3.0 (doctor reports the partial coverage).
- CLI errors are printed to stderr instead of only to `rms.log`.
- **Idle MCP servers held the embedding model in memory:** every `rms-memory serve` process loaded the model at start-up and kept it for its whole life, multiplied by every IDE and agent that runs a server. The model is now loaded on the first embedding call and released after five minutes without one (`RMS_MEMORY_MODEL_IDLE_SECS` overrides this); the first search after a release reloads it. Embedding batches are smaller (8 texts), which caps the ONNX runtime's memory peak.
- **Injected rule blocks no longer pollute memory search:** a link-only import of a repository whose `.cursorrules`, `AGENTS.md`, `CLAUDE.md` and similar files contain only the block RMS Memory injected created one note per file, all repeating the memory protocol (`rms_hygiene` reported them as duplicates). The index now drops `<!-- RMS-MEMORY-START -->…<!-- RMS-MEMORY-END -->` blocks from every note, rows indexed with them are reindexed on the next sync, and `import` skips rule files that contain nothing else.
- **`rms.log` grew without limit:** every CLI and server process appends to `~/.rms-memory/rms.log`, and LanceDB logged each dataset load and query plan at INFO (one user's log reached hundreds of megabytes). LanceDB messages below WARN are now dropped, and a process that starts when the log is over 20 MB moves it to `rms.log.1`.
- **MCP roots given as plain paths:** clients that send `roots/list` entries as absolute paths instead of `file://` URIs were ignored ("only file:// roots are supported"); absolute paths are now accepted.
- **Doctor `supersedes` check:** a `supersedes` value that names an existing vault path (as hand-written notes do) is no longer reported as broken; only values that match neither a note id nor a path are. A path also counts when that note was archived by `prune` under `artifacts/pruned/<date>/`.
- **Searches waited for the whole background sync:** the start-up sync, the file watchers and `rms_sync` / `rms_reindex` held the embedding model for the entire run, so the first search after the vault changed (for example after `git pull`) waited until every changed note was re-embedded, often long enough for agents to treat the call as failed. Runs now take the model per batch, and searches embed their query in between. Sync also replaces the rows of changed notes in one step after they are embedded, so they stay searchable during the run, an interrupted sync no longer drops them, and a note whose embedding fails keeps its previous rows.
- **Read-only vaults could become writable again:** releases before 1.3.0 rewrite `registry.toml` without the fields they do not know, so changing a setting in an older GUI or CLI silently dropped `read_only` from an attached Obsidian vault. Read-only vaults are now also listed in `~/.rms-memory/read-only-vaults`, which older releases leave alone. The protection lives only in `~/.rms-memory`: deleting or recreating that directory forgets which vaults are read-only, so run `projects attach-obsidian` again afterwards.
- **`serve --http` token file permissions:** an existing `~/.rms-memory/http-token` that was group- or world-readable kept its permissions; it is now restricted to the owner (0600) when read.
- **A malformed MCP request ended the stdio session:** a request the server could not parse (for example without `jsonrpc`) closed the connection; it now gets an Invalid Request error and the session continues.
- **Vaults with `[`, `]`, `*` or `?` in their path** found no notes: the path was read as a glob pattern.
- **`rms-memory init` in a registered folder** replaced the registration (and reset its settings). It now refreshes the rules of the existing project, and refuses when the folder name is another project's key or the folder is an attached read-only vault.
- **`rms-memory log`** could print newly appended lines twice.
- **Searches with no hits failed:** a hybrid or keyword query that matched nothing returned an error (`'path' column is not a StringArray`) instead of an empty result; empty result batches are now skipped.

### Changed
- CLI `doctor` prints the same report as MCP `rms_doctor` (one implementation), so both count the same issues. A folder name that differs from the project key is now a note, not an issue.
- Keyword-only search is used only for single tokens and identifier-like queries (digits, `-_./:#@`, ALL-CAPS, camelCase); other short queries go through hybrid search.
- MCP and companion GUI release versions are aligned at **1.3.0**.

## [1.2.2] - 2026-10-13

### Fixed
- **Empty frontmatter crash:** a document starting with `---\n---` (empty YAML block) no longer panics the server during parse, `rms_write`, fingerprinting or audit stamping. Frontmatter splitting is shared in `rms_memory_core::frontmatter` and never slices past the closing delimiter.
- **`rms_write` append/replace dropped frontmatter:** `append` now keeps the existing YAML (id, tags, `valid_until`, supersession links) and appends only to the body; `replace` keeps existing keys unless the new content overrides them. Append to a document with invalid YAML is refused instead of silently discarding it.
- **Renamed or moved notes stayed indexed under the old path:** incremental sync now reindexes every file whose path is new to the index, deletes the stale chunks, and reindexes unchanged copies that share the same frontmatter id so duplicates are not dropped.
- **`doctor --repair-frontmatter` rotated ids instead of fixing them:** with `id: null` followed by the real id, the repair kept the null line, dropped the real id and appended a new UUID, leaving a duplicate key and changing the note's stable id on every run. It now keeps the first real id, drops null/empty id lines, handles an empty frontmatter block, and is idempotent.
- **Trash was searchable:** Markdown discovery skips hidden directories inside the vault (`.rms-memory/trash`, etc.), matching the document list.
- **`rms_graph ensure`** rebuilds the vault link graph when no vault nodes exist, even if code nodes are present.
- **MCP `rms_doctor`:** stale `learned_at` entries are reported as notes (informational, as in the CLI) instead of inflating the issue count; a Markdown discovery failure is reported as an issue instead of an empty, healthy report.

### Changed
- MCP and companion GUI release versions are aligned at **1.2.2**.
- Supply-chain gate: `unsafe-libyaml` (via `serde_yaml`) is listed as an accepted unmaintained advisory (RUSTSEC-2024-0449) in `deny.toml`; it is not a vulnerability.

## [1.2.1] - 2026-10-01

### Fixed
- **Graph edge overrides:** GUI graph editing now uses the durable edge key and current CAS revision. Suppressed edges remain available in a dedicated graph query with their override metadata, allowing restore after reload without exposing suppressed edges in normal graph views or MCP queries.
- **AppImage launch failure:** Linux release packaging repairs and verifies `AppRun.wrapped` executable permissions in the final AppImage payload.
- **Federated search refusals:** requesting graph neighbors or file history together with multi-project federation now returns a hard tool error, rather than being converted into a search abstention.
- **Companion GUI dependency:** the 1.2.1 desktop lockfile requires patched DOMPurify 3.4.16 or later for Milkdown (GHSA-p98j-92pf-mc4p).

### Changed
- MCP and companion GUI release versions are aligned at **1.2.1**.

## [1.2.0] - 2026-09-15

After **1.1.2**: agent-facing durable knowledge graph over MCP, post-`rms_write` vault graph refresh, and honest CLI GUI/AI status labels. ADRs: `decisions/agent-facing-knowledge-graph-mcp.md`, capability matrix `artifacts/agent-capability-matrix-2026-09-15.md`.

### Added
- **`rms_graph` MCP tool:** `status` / `ensure` / `neighbors` / `path` / `snapshot` / `semantic` / `create_edge` / `suppress_edge` / `edge_override` / `export_dot`. Mutations require explicit `project`. Durable Markdown/code graph is MCP-first (not GUI-only). Structured JSON responses.
- **CLI** `rms-memory graph …` mirrors the MCP graph actions.
- **`rms_doctor` / `rms_reindex` / `rms_sync` MCP tools:** seven-point health report; full rebuild (requires `project`); incremental sync.
- **Search** optional `include_graph_neighbors` attaches neighbor summaries per hit. **Rejected** together with `projects: […]` federation.
- **Post-write vault graph refresh:** successful `rms_write` reconciles Markdown links and returns `graph_refresh` status in structuredContent (write still commits if refresh fails).
- **CLI** `rms-memory features` + top-level `--help` status banner: real local GUI/AI detection (`GUI: installed|not installed · AI: configured|not configured`). Catalog tags `GUI` / `AI` / `GUI+AI` are yellow when GUI is absent, gray when installed. Soft CTA only when GUI is missing. Never paywalls MCP core; no visual GraphView/editor in CLI.
- Doctor prints the same status banner tip.

### Changed
- `rms_system_instructions` documents GRAPH + MAINTENANCE loops.
- Injected rule templates mention graph traversal alongside search/read/write.
- Root docs aligned to **1.2.0**; companion GUI lockstep **1.2.0**.
- README federation wording: when both `project` and `projects` are set, `projects` wins.

### Explicitly out of this release
- Porting visual GraphView / Markdown editor into CLI; Doctor/reindex as MCP tools (P1); paywalling any MCP core surface.

### Verification
- Unit: write→graph neighbors freshness; graph neighbors/path; federation+graph refuse; companion status banner / label modes; `mcp_stdio_smoke` lists `rms_graph`.
- `cargo fmt --all`, `cargo clippy` on touched crates with `-D warnings`.

## [1.1.2] - 2026-09-08

After **1.1.1**: write dry-run previews and derived `code_path` file→commit history. Companion GUI adopts the **same `1.1.2` product version** (docs/path-dep; no new GUI panels for these MCP tools). ADRs: `decisions/rms-write-dry-run-2026-09-08.md`, `decisions/file-git-history-index-2026-09-08.md`.

### Added
- **`rms_write(dry_run)`:** plan→commit split; JSON preview of create/update/noop without disk or index side effects. Content fingerprint strips volatile `timestamp` / `last_modified_by` so stamp-only refreshes are noop. Create without `id` uses stable UUID v5 (`project:path`) so dry_run `item_key` matches a subsequent write.
- **`rms_file_history`:** derived `code_path` git file→commit cache in Lance as normalized `(file_path, commit_sha)` rows. Actions: `query` / `catch_up` / `reindex` (MCP `reindex` requires explicit `project`). Lazy SHA catch-up; advance `last_indexed_sha` only after successful upsert. Default `git log --no-merges`; v1 does **not** use `-M`/`--follow`. Catch-up/reindex enforce commit-count budgets (2k / 50k); hex SHA allowlist on meta/range args.
- **CLI** `rms-memory file-history catch-up|reindex|query` — `reindex` requires `--project`.
- **Search** optional `include_file_history` attaches the last 3 commits to **code** hits (lazy catch-up, fail-closed). **Rejected** together with `projects: […]` federation. Stdio smoke expects `rms_file_history` in `tools/list`.

### Changed
- `rms_system_instructions` mentions `dry_run` and `rms_file_history` (prefer over shell `git log`).
- `inject_audit_metadata` honors `args.id` when minting frontmatter id.
- Root docs aligned to **1.1.2**.

### Explicitly out of this release
- Vault-git history index; rename-follow; GUI Search/Editor panels for dry_run / file history; merging `sync_vault` with git pull semantics.

### Verification
- Unit: write dry_run (create / stamp-only noop / update / stable item_key / real write); file_history parse + SHA reject; federation+history guard; `mcp_stdio_smoke` lists `rms_file_history`.
- `cargo fmt --all`, `cargo clippy` on touched crates with `-D warnings`.

## [1.1.1] - 2026-09-08

Released after **1.1.0**: safe vault prune (CLI + MCP), CLI crate extraction slice, stdio smoke gate, crates.io flatten fix for `rms-memory-cli`. Companion GUI adopts the **same `1.1.1` product version** (installers + signed updater on this release page).

### Added
- **`rms-memory prune`:** dry-run (default) / `--apply` archives superseded notes older than `--older-than-days` (default 30) under `artifacts/pruned/YYYY-MM-DD/` with `manifest.jsonl`. Skips pinned notes, wiki, trash, and prior prune batches. Never deletes.
- **`rms_prune` MCP tool:** same safe-by-default pruning flow for agents; structured JSON report; `apply` defaults to `false`.
- **MCP stdio smoke test:** `tests/mcp_stdio_smoke.rs` (initialize + `tools/list`, asserts `rms_prune`) wired in CI (`test.yml`).

### Changed
- **CLI crate extraction (first slice):** cycle-free `gc` and `prune` live in `rms-memory-cli`; umbrella keeps thin re-exports; `serve` stays local (no cycle through `mcp_server`).
- **crates.io flatten:** staging tree also inlines `rms-memory-cli` (fixes publish after the CLI slice).
- **Toolchain:** `rust-toolchain.toml` + Dockerfile pin **Rust 1.96.1**.
- Docs / ROADMAP / Walkthrough / README MCP tools / `docs/crate-split.md` / GUI-README aligned to prune + cli slice + **1.1.1**.

### Verification
- `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests + stdio smoke.
- Doctor remains 7/7; prune never deletes and skips pinned/wiki/trash.
- Tag `v1.1.1`: GitHub Release (portable + deb/rpm) + crates.io **`rms-memory-mcp` 1.1.1**; GUI installers and `latest.json` updater mirror attached to the same public release.

## [1.1.0] - 2026-07-27

Hotfix release: **1.0.9 shipped with broken import link stubs** in the GUI editor (vault `link:` files could not resolve to repository sources). Companion GUI adopts the **same `1.1.0` product version**.

### Fixed
- **crates.io publish = umbrella only:** workspace members stay `publish = false`. Publish flattens path crates into a staging tree and uploads **only** `rms-memory-mcp` (no more `rms-memory-{core,index,vault}` on the registry).
- **Link file resolution (regression from 1.0.9 / `fa17250`):** `resolve_link_in_vault` again follows import stubs to the registered `code_path` (e.g. `guides/README.md` → repo `README.md`, `rules/*.md` → `.cursorrules`). Targets must canonicalize inside the vault **or** the project code path; symlink escapes outside both roots remain blocked. `DocumentService`, MCP read/write tools, and the indexer pass `code_path`.
- **CI `cargo-deny` install:** self-hosted runner skips reinstall when `cargo-deny` is already on PATH (fixes `binary already exists` failure).

### Changed
- Product version **1.1.0** (semver minor: user-visible regression fix + publish workflow correction after a bad 1.0.9 release).

### Verification
- Unit: link resolution via `..` into `code_path`; symlink escape still rejected; `DocumentService::read` on repo-linked stub.
- `./build.sh` + GUI editor opens `guides/README.md` against live vault.

## [1.0.9] - 2026-07-26

Hardening leftovers after 1.0.8, Cargo workspace crate-split, cross-project federated search, and concurrent multi-project bind cache. Companion GUI adopts the **same `1.0.9` product version**.

### Fixed
- **Versioned release assets (mandatory):** portable MCP archives are now `rms_memory_mcp_<version>_<target>.{tar.gz,zip}`. The optional `expected_version` workflow input is removed — version has exactly one source (the validated `release_tag`). Unversioned archive templates are gone; packaging asserts `VERSION` is non-empty so an unversioned artifact is unrepresentable. `install.sh` / `install.ps1` derive the version from the release tag and always request the versioned URL (no unversioned fallback).
- **Yanked `spin 0.10.0`:** lockfile bumped to `0.10.1` (was pulled via `lancedb → lance-testing → pprof`).
- **Pre-release audit fixes:** tag push no longer auto-runs `cargo publish` (path-only workspace members); Wiki `self_cli_help` uses in-process clap via `WikiService::with_cli_help` / `render_cli_help` (no PATH `rms-memory` spawn); federated `projects` wins when `project` is also set (agent rules stay compatible) and is capped at 8 keys; bind eviction **aborts** watcher tasks after the 5s join timeout.
- **CI runs Clippy/tests with `--workspace`** so core/index/vault crate tests are not skipped after the crate-split.

### Added
- **Cargo workspace crate-split:** `rms-memory-core` / `rms-memory-index` / `rms-memory-vault` (+ reserved `rms-memory-cli`). Root `rms-memory-mcp` remains the umbrella binary + MCP/tools/rules_injector and re-exports every former `rms_memory_mcp::<mod>` path for the GUI. See `docs/crate-split.md`.
- **Release asset-name contract:** `scripts/check-release-asset-names.sh` wired into CI (`test.yml`) — asserts versioned portable/package/GUI name formulas and rejects unversioned workflow templates.
- **Cross-project federated search:** `projects: [key, …]` on `rms_search` / `rms_code_search` (mutually exclusive with `project`). Read-only composition across isolated stores; each hit tagged `project: <key>`; merge via existing RRF. Does **not** change the active bind.
- **`cross_project_vault` registry flag** (default `false`) + CLI `rms-memory config --cross-project-vault true|false`. Consulted **only when `projects.len() > 1`** with `corpus=vault|all`. Partial allow → hard tool error (no silent degrade to code-only). Single-element `projects=[A]` bypasses the gate (same as `project=A`).
- **Concurrent multi-project bind cache:** up to `MAX_BOUND_PROJECTS = 4` warm Store+watcher pairs; LRU by last successful tool-call; eviction cancels watchers **and joins** their tasks before dropping the Store. Indexer remains process-singleton.
- **`cargo deny` CI gate** (advisories/bans/sources) with documented ignore list for unfixable transitive advisories.
- ADRs: `decisions/cross-project-federated-search.md`, `decisions/mcp-concurrent-bound-projects.md`. Crate-split analysis: `architecture/crate-split-dependency-analysis.md` (inversions applied; physical extraction landed).

### Changed
- Homebrew dispatch payload now includes `version` alongside `tag`.
- Failure-atomic rebind ordering retained and covered by forced store-open failure unit tests; `inject-rules` refuse covered by command-level unit tests.
- Dependency inversions for the split: `Store::for_workspace` (workspace no longer opens LanceDB); `InjectOptions` in workspace; `audit::inject_audit_metadata` (document_service no longer depends on MCP tools).

### Explicitly out of 1.0.9
- Publishing internal workspace members to crates.io (members are `publish = false` / path-only; umbrella publish needs a follow-up strategy — see `docs/crate-split.md`). Release workflow no longer auto-runs `cargo publish` on tag push (opt-in `workflow_dispatch` only, and even then refuses while members are path-only).
- Agentic pruning / consolidation and remote Vector DB backends — remain post-1.0.9 / former v2.0.

### Verification
- Unit: federated policy (single-element OK, multi without allow hard-fails, all-or-nothing, mutual exclusion); concurrent bind (`MAX_BOUND_PROJECTS=4`, eviction joins watcher task); failure-atomic rebind; inject-rules refuse. **173 workspace tests green**.
- `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny --locked check advisories bans sources`, `./scripts/check-release-asset-names.sh`.
- GUI `cargo check --lib` + frontend `tsc --noEmit` green against the path-dep (unchanged import paths).

## [1.0.8] - 2026-07-26

Multi-project MCP routing fix. Companion GUI adopts the **same `1.0.8` product version**.

**Why not 1.0.7:** `1.0.7` already shipped with sticky single-vault binding (`already bound to project 'X', not 'Y'`). Agents in other registered repos could not write their own vaults. That contract is superseded here.

### Fixed
- **MCP multi-project rebind:** explicit `project` on any tool call switches the active vault (cancels previous watchers, opens the target store). Sticky “already bound… refusing to switch” is removed — one Cursor MCP process can serve all registered projects. Ambiguity without `project` remains fail-closed (no silent pick-first / no global-vault fallback).
- **Empty `roots/list` → process cwd:** when Cursor advertises roots but returns no registered project, MCP tries `Workspace::discover(cwd)` before staying unbound. Same fallback on the first tool call without `project` while unbound.
- **Wrong-vault binding on sibling paths:** workspace discovery compared a byte-level string prefix, so a registered `/repo` also captured `/repo-old`, `/repo2`, and `/repository`. Combined with the new cwd fallback this could route reads *and writes* into a neighbouring project's vault. Discovery now uses a component-aware `Path::starts_with` on canonical paths and picks the longest match by path-component depth.
- **Failure-atomic rebind:** `bind_workspace` cancelled the active watchers *before* opening the target store, so a failed open left the previous project bound but watcher-less. The new store is opened and validated first; old watchers are cancelled only after that succeeds.
- **`inject-rules` fail-closed:** standalone `rms-memory inject-rules` on an unregistered directory fell back to the folder basename and wrote a mandatory `project: "<basename>"` that `rms_projects` cannot resolve. The single-path command now refuses unregistered paths; `--all` (registry-sourced) and `init` (basename fallback for the not-yet-registered case) are unchanged.
- **Installer 404:** `install.sh` / `install.ps1` requested `rms-memory-<target>.{tar.gz,zip}` while releases publish `rms_memory_mcp_<target>.*`. Both one-line installers now request the published asset names.
- **Stale packages in published releases:** the persistent self-hosted release target retained `.deb`/`.rpm` from earlier versions — a `1.0.6` RPM shipped inside the `1.0.7` release. Packaging now clears `$CARGO_TARGET_DIR/{debian,generate-rpm}` before regenerating, so only the current version is uploaded.
- **Manual release dispatch could attach the wrong revision:** `workflow_dispatch` accepted `release_tag` but every job checked out the branch tip, and the Cargo version was validated only in the late crates.io job. `plan` now checks out the requested ref and verifies `Cargo.toml` against the tag *before* any build; `build`, `release`, and `publish-crates` check out that same tag.

### Added
- **`rms-memory inject-rules [--all]`:** re-injects managed IDE rule blocks with the concrete registry key without re-running `init` registration. Templates now **require** `project: "<key>"` on every memory tool call (not only when unbound).
- **Full CLI config coverage:** `rms-memory config` gains `--max-backups N` (global) and per-project `--include` / `--exclude` (validated globs); `--auto-import` validated; any flag is fully non-interactive; flagless run prints global **and** matched-project settings.

### Changed
- `rms_system_instructions` describes an *active* project and states that explicit `project` rebinds.
- ADR: `decisions/mcp-explicit-project-rebind.md` supersedes the refuse-to-switch clause of `mcp-workspace-routing-roots-and-project-fallback-2026-07-16`; follow-up `decisions/mcp-cwd-fallback-and-mandatory-project-key.md`.

### Verification
- Unit: sticky refuse strings gone; rule templates require `Always pass project:`; empty-roots cwd fallback path present; inject basename fallback; config flag/glob/strategy tests; sibling-prefix routing regression (`/repo` must not match `/repo-old`, `/repo2`, `/repository`); **154 lib tests green**.
- Pre-release audit closed six findings (3 × P1, 3 × P2) covering installer asset names, stale release packages, sibling-prefix vault binding, rebind atomicity, `inject-rules` key invention, and manual-dispatch revision pinning.
- Gates re-run after the fixes: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`; both release workflows parse as YAML; `bash -n scripts/install.sh`.
- Manual: `inject-rules --all` updated 14/14 registered projects; `rms-ds.com` rules contain `project: "rms-ds.com"`.
- Release binary installed via `build.sh` → `/usr/local/bin/rms-memory` **1.0.8** (restart IDE MCP processes to pick up).
- Companion GUI **1.0.8** (unified tag / numbering).

## [1.0.7] - 2026-07-25

Bounded recall, vault-native knowledge lifecycle, and session continuity (second-brain mapping onto Markdown + LanceDB, not a SQL memories table). Companion GUI adopts the **same `1.0.7` product version** (shared GitHub Releases tag / numbering).

### Added
- **`rms_search` decision envelope:** responses include `{ decision: inject|abstain, reason, injected_ids, results }` (additive; existing `results` shape preserved).
- **`max_chars`:** total injected content budget (default **2000**); weaker hits truncated/dropped to stay in budget.
- **`min_score`:** optional relevance floor (0..1). Best hit below threshold → **abstain** with empty `results` (fail-closed).
- **Fail-closed search:** index/embedding failures return an abstain envelope instead of a hard tool error for agents.
- **Supersession frontmatter:** `status` (`active`|`draft`|`superseded`), `supersedes`, `superseded_by`; Lance default recall keeps NULL/active/draft and excludes superseded.
- **Soft supersede on `rms_write`:** optional `supersedes: <relative vault path>` stamps the new note and marks the predecessor superseded with bidirectional ids.
- **Temporal validity:** optional `valid_from` / `valid_until` / `learned_at` in frontmatter; indexed and applied in `vault_recall_filter`.
- **Doctor `[7/7] Knowledge freshness`:** expired `valid_until`, broken supersession links (issues); old `learned_at` without `valid_until` (informational).
- **Query-aware FTS prefer:** short keyword/path queries (≤3 tokens, ≤48 chars) try Lance FTS-only first, then fall back to hybrid; envelope may include `retrieval_mode: fts_prefer|hybrid`.
- **Checkpoint MCP tools:** `rms_checkpoint_save` / `done` / `load` / `query`. Checkpoints are plain Markdown under `artifacts/checkpoints/` (`type: checkpoint`, `status: active|done`, `goal`, `pending`, `links`); closing writes a durable session summary under `artifacts/sessions/`. `status: done` drops out of the default recall filter automatically — no new storage, no tiers.
- **`rms_overview`:** structured orientation for exactly one project — document counts by folder/status, recent notes, active checkpoints, coverage metadata. Fail-closed scoping: requires a bound workspace or explicit `project`; never aggregates across projects.
- **`rms_system_instructions`:** returns the canonical memory-usage protocol so agents can self-bootstrap without injected rule files.
- **Structured MCP responses:** continuity tools return `structuredContent` alongside pretty-JSON text (one contract for agents and the GUI).
- **`rms-memory hook` CLI (editor-agnostic L3):** `--event session_start|pre_compact|session_stop [--project <key>] [--cwd <dir>] [--apply --name … --goal … --pending … --summary …]`. Machine-readable JSON on stdout; Cursor/VS Code/Neovim/CI wire thin adapters to this CLI instead of any IDE-specific format. Fail-closed project resolution (explicit key or unique registry match; no global fallback).
- **Installer capability matrix:** `rms-memory install` prints an honest L1 (MCP config) / L2 (rules injection) / L3 (continuity hooks) report with a ready-to-paste Cursor `hooks.json` adapter example.
- **Frontmatter:** `goal`, `pending`, `links`, `done_at` fields for checkpoint/session notes; **`pinned`** bypasses temporal/`min_confidence` recall gates (status still applies); indexed as Lance `pinned='true'`.
- **`rms_read` `noPromote`:** accepted for explicit read-without-side-effects contracts (vault reads were already side-effect free).
- **L3 installer adapters:** `rms-memory install` writes thin Cursor `hooks.json` entries + shared/Claude/Neovim scripts that call `rms-memory hook`; uninstall strips managed hooks only.
- ADR: vault `architecture/bounded-recall.md`.

### Changed
- ROADMAP: stale **pruning** (future/v2) is distinct from vault-native **supersession** + temporal recall gates.

### Fixed
- **NULL confidence round-trip:** `extract_results` no longer maps Arrow null `confidence` to `Some(0.0)`; unset confidence stays `None` after search (fail-open `min_confidence` semantics preserved for agents reading hits).
- **L3 hook script path escaping:** installer embeds the executable path as a single-quoted bash literal (neutralizes `$`, backticks, spaces, and quotes from `current_exe` / CLI install paths).
- **Invalid Cursor `hooks.json`:** parse failures now `tracing::warn!` + print the path before backing up and rewriting managed hooks (same visibility pattern as Zed JSONC skip).

### Known issue (fixed in 1.0.8)
- Sticky MCP bind refused `project` switches after the first vault — broke multi-repo Cursor/global MCP use. See **1.0.8**.

### Verification
- Unit/integration: search abstain/budget/RRF; soft supersede; vault recall filters; freshness datetime parse; `prefers_fts_query`; **real Lance FTS search excludes `status=done`/`superseded` while keeping `active`**; **NULL confidence passes `min_confidence` but weak score still abstains under `min_score`**; checkpoint save→update→load→done; hook project resolution refusals; full suite green.
- Manual: `hook --event session_start --project rms-memory-mcp` returns the live overview JSON; unregistered `--cwd` exits 1.
- `cargo check` / targeted `--lib` filters clean.
- Companion GUI **1.0.7**: Search + Continuity tabs; `serde_gui` camelCase boundary; About Pro UX (`licenseExpiresAt`, no leftover trial chrome); entry JS budget **152 KiB**; docs/CHANGELOG aligned.

## [1.0.6] - 2026-07-23

Line closed 2026-07-23. Includes everything shipped after **1.0.5** (wiki generator through path-scoped watcher, write isolation, and docs).

### Added
- **Reliable MCP project routing:** clients that omit legacy `rootUri` are resolved through MCP `roots/list`; every vault/code tool also accepts an explicit short `project` key, and the unbound `rms_projects` tool lists valid keys.
- **Safe registry removal:** `rms-memory projects remove <key>` removes an erroneous project mapping without implicitly deleting its vault files.
- **Transport-neutral project lifecycle API:** `ProjectService` keeps unregister and permanent data deletion as separate operations. Destructive deletion requires the exact project key, is restricted to a dedicated child of the configured master vault, removes only the vault and derived index, and never touches source code.
- **Companion GUI lifecycle controls:** project settings expose separate unregister and permanent-delete actions, exact-key confirmation, an unsaved-settings guard, non-blocking Tauri execution, and safe scope refresh after removal.
- **Navigable code structure graph:** every code reindex derives a deterministic `project → folder → file → symbol` hierarchy using resolved `contains` edges under the versioned `code-structure-v1` extractor.
- **Wiki Context Pack Generator (`rms-memory wiki`):** assembles verified context packs from vault documents, code index, project files, and CLI help. Produces deterministic `context-pack.md` + `agent-task.md`. Supports custom YAML manifests with budget controls, RRF dedup, and semantic truncation.
- **`rms_wiki_pack` MCP tool:** JSON-RPC wrapper over `WikiService::generate()`.
- **`RetrievalService`:** public facade over `Store` — used by MCP tools and `WikiService`.
- **`rms-memory projects`:** CLI `list` / `locate --vault/--project` for registry diagnostics.
- **Project Label Provenance:** `project: <key>` in YAML frontmatter — set on first write, preserved on updates, rejected on conflict. Custom keys preserved via `serde_yaml::Mapping`.
- **Codex / ChatGPT IDE support:** TOML-aware installer patcher (`inject_toml`) for `~/.codex/config.toml` `[mcp_servers]`.
- **Centralized Wiki path policy** (`src/path_policy.rs`): case-insensitive `<vault>/wiki/**` exclusion shared with the companion GUI; Doctor check **Wiki index isolation**.
- **DocumentService wiki-safe channel** (`read_wiki` / `write_wiki` / `create_wiki` / `delete_wiki`): containment + ETag without audit-frontmatter injection for managed Wiki pages.
- **Path-scoped code watcher reindex** (`try_index_code_paths`): dirty-path set from notify events; segment + graph patch without full generation prune; full-walk fallback when cold / empty / >200 paths / channel overflow.
- **`Store::upsert_derived_graph_patch`** for incremental graph upserts.
- **`SECURITY.md`**, **`NOTICE`**, and **`scripts/bench_large_vault.sh`** large-fixture perf smoke.

### Security
- **Path traversal hardening (wiki):** `resolve_files` canonicalizes paths, validates workspace containment, and hard-excludes `.env*`, `*secret*`, `*.pem`, `*.key`.
- **Global vault fallback removed:** bad or missing `rootUri` returns an error with diagnostic logging.
- **Panic-free write tool:** `inject_audit_metadata` returns `Result` — project conflict is recoverable.
- **Vault-aware `link:` resolution:** after resolving frontmatter links, paths must canonicalize inside the vault; symlink targets outside the vault are rejected on read and write.
- **Wiki write isolation:** `rms_write` requires `.md` and rejects `wiki/**`; canonical DocumentService list/read/write/create/rename/delete exclude or reject `wiki/**` via `path_policy`.
- **`rms_wiki_pack` manifests** must resolve under the vault (no absolute escape, `..`, or symlink escape).

### Fixed
- **Release Linux self-hosted:** skip `sudo apt-get` (no passwordless sudo); verify `pkg-config`/`openssl` instead. Apt install remains only on GitHub-hosted Linux matrix rows.
- **CI cost:** persistent `$HOME/.cache/rms-ci/.../target` on Contabo; no mid-build cancel; release `workflow_dispatch` can build `linux-x64` only (skip paid macOS/Windows minutes); registry cache without uploading multi-GB targets.
- **Fastembed init under parallel tests/CI:** `Indexer::new` serializes model load, retries hf-hub blob lock / ONNX retrieve failures, skips process CWD changes, and only overrides `TMPDIR` when system temp is not writable (avoids tempfile+gitignore flakes).
- **Antigravity workspace initialization:** globally launched MCP processes no longer depend on process CWD (`/`). Injected agent rules carry the repository's concrete registry key.
- **Plain Markdown frontmatter repair:** `doctor --repair-frontmatter` backs up legacy Markdown without YAML, adds one stable UUID, preserves the body.
- **Thread pool reduction:** ONNX `with_intra_threads(1)` + tokio `worker_threads=2`.
- **Fast-path skip fix:** `get_file_timestamps()` returns `(doc_id, timestamp)`.
- **Single `Arc<Mutex<Indexer>>`:** shared between search handler and background sync.
- **`--refresh-code` works:** `WikiGenerateRequest.refresh_code` triggers `code_indexer::index_code_full()`.
- **Per-command `self_cli_help`:** uses `find_subcommand().render_help()`.
- Clippy `collapsible_if` in `project_migrate.rs` rollback path.

### Changed
- **Fail-closed resolution order:** explicit scope / legacy `rootUri` → negotiated `roots/list` → tool-level `project` key. Process CWD only for clients without Roots and never when it is `/`.
- **Project-aware agent rules:** injected Cursor, Claude, Zed, Gemini, and general rules include the concrete registry key.
- **`inject_audit_metadata` rewritten:** `serde_yaml::Mapping` preserves custom user YAML keys.
- **`WikiService` uses `RetrievalService`** instead of direct `Store` calls.
- **`ignore::WalkBuilder` in `resolve_files`:** nested `.gitignore` support.
- **`pack_id` includes Git revision** for reproducible builds.
- **CLI commands unified:** `rms-memory projects`, `rms-memory wiki`.
- **Graph Store Query API:** `Store::query_graph_nodes()` / `query_graph_edges()`; `from_string()` / `into_string()` on graph keys.
- Vault Markdown discovery, incremental/full indexing, Markdown/code watchers, code walking, federated search, graph reconciliation and Wiki context-pack input exclude `<vault>/wiki/**` consistently.
- Legacy Wiki-derived records are purged by normalized path during sync/reindex while files stay on disk.
- MCP remains AI-free: organizer/Wiki LLM orchestration lives only in the GUI.
- Embedding batch size raised 8→32 for vault and code indexing (intra-threads remain 1).
- Semantic graph embeds selected node queries in one batch instead of one ONNX call per node.
- Docs: unsigned/manual macOS GUI distribution and Gatekeeper workaround documented until Apple notarization; companion GUI secrets `RMS_LICENSE_PUBLIC_KEY` + `RMS_MEMORY_MCP_TOKEN` noted.

### Verification
- Installed-binary routing gate from `cwd=/` with short project key.
- `cargo test --lib`: 122 passed (incl. `path_scoped_*`, wiki isolation, containment).
- `cargo clippy --all-targets -- -D warnings`: clean.

## [1.0.5] - 2026-07-13

### Added
- **Semantic code parser spike:** Tree-sitter Rust extraction now produces stable semantic items for functions, structs, enums, traits, impl blocks, and module docs, with preamble-aware fixtures covering nested modules, attributes, generics, and multiple inherent impls.
- **Go semantic code adapter:** the 1.0.5 code corpus now dispatches Rust and Go through a language registry. Go indexing covers package docs, functions and receiver methods, structs, interfaces, aliases, constants, variables, import/call graph hints, stable IDs, preamble-aware chunks, and code-search language metadata.
- **Multilanguage code adapters:** the registry now dispatches JavaScript/JSX, TypeScript/TSX, Python, C, C++, Java, Ruby, Swift, and Vue SFC inline scripts in addition to Rust and Go. C/C++/Java/Ruby/Swift emit conservative unresolved import/include and call hints; Vue maps embedded JS/TS symbols back to the `.vue` host file.
- **Per-project language policy:** `code_languages = ["auto"]` is the backwards-compatible default. `rms-memory config --code-languages <comma-list>` validates and persists an allow-list used consistently by manual reindex and the watcher.
- **Preamble-aware code segmentation:** oversized semantic items receive stable segment indexes; each segment repeats its documentation, attributes, and declaration signature while retaining bounded body overlap.
- **Manual semantic code indexing:** `rms-memory reindex --code` now builds an isolated LanceDB `code_chunks` table from supported source files while respecting nested `.gitignore`, hard exclusions, a 512 KiB file limit, and embedding batches of eight.
- **GUI-ready graph foundation:** canonical Vault/code/external node keys, versioned derived-edge identities, provenance and resolution contracts, plus separate graph node, edge, and user-override schemas prepare the core for editable visual relationships without tying it to MCP or HTTP.
- **Revisioned configuration core:** CLI and MCP configuration access now go through `ConfigManager`, which uses a cross-process lock, compare-and-swap revisions, atomic persistence, subscriptions, and a file watcher while preserving the last valid snapshot after malformed external edits.
- **Transport-neutral jobs and events:** `JobManager` provides structured progress, cooperative cancellation, terminal-state protection, and bounded typed event subscriptions for future CLI, MCP, and GUI adapters.
- **Durable editable graph core:** graph nodes, derived/user edges, and overrides now persist in separate LanceDB tables. Reconciliation upserts complete generations before pruning stale derived rows, while manual rows and suppress/restore overrides remain intact; override writes use compare-and-swap revisions.
- **Incremental code embeddings:** code reindex now upserts stable segment ids, reuses vectors for unchanged content hashes, and deletes only no-longer-emitted segments instead of recreating the whole code table.
- **Rust relationship hints:** code reindex materializes module `use` declarations, trait implementations, and function/method call syntax as extractor-versioned graph edges. They are explicitly marked unresolved lexical hints, not a compiler-accurate call graph.
- **Markdown relationship graph:** vault full indexing and changed-file sync now materialize `links_to` edges. Known document paths resolve to stable Vault nodes; missing targets are retained as unresolved external nodes.
- **Federated retrieval:** `rms_search` now accepts `corpus=vault|code|all`, and `rms_code_search` exposes a code-only path with file/symbol/line metadata. Mixed-corpus retrieval uses deterministic Reciprocal Rank Fusion rather than incompatible raw vector distances.
- **Multi-process verification:** regression tests now exercise three independent writer processes, concurrent reader availability, and lock-owner crash recovery for the per-project index lock.
- **Opt-in code watcher:** project configuration now supports `code_index_mode = "off" | "manual" | "watch"` (default `off`). Watch mode debounces enabled supported source paths for three seconds and shares a completed-generation marker to prevent duplicate cross-IDE reindexes.
- **Codex IDE support:** `rms-memory install` now auto-injects into `~/.codex/mcp.json` alongside existing IDEs.

### Fixed
- **Memory frontmatter integrity:** `rms_write` now places the closing YAML delimiter on its own line and assigns an ID to newly created or legacy ID-less records. `doctor --repair-frontmatter` recovers the known attached-delimiter form and adds UUIDs to valid legacy records without IDs, always after creating backups.
- **Code-index merge collisions:** conflicting parser segments that share a nominal stable ID now receive a deterministic content-hash suffix instead of aborting the entire LanceDB merge. CLI command failures now return a nonzero exit status.
- **Self-sustaining CPU storm:** malformed YAML frontmatter is now reported as an error instead of being treated as missing metadata. Background indexing no longer calls `ensure_id()` or writes to Markdown files.
- **Cross-IDE indexing amplification:** vault sync and full reindex use a per-project filesystem lock. Watcher sync retries after lock contention while manual commands wait asynchronously.
- **Lock diagnostics:** `.index.lock` records owner PID and acquisition time. `doctor` reports active owners and clears stale metadata only after acquiring the OS lock; it never unlinks based only on PID state.
- **Frontmatter recovery:** `rms-memory doctor --repair-frontmatter` removes duplicate top-level `id:` keys after creating a timestamped backup. `--repair-path` can target one file inside a registered vault. Other YAML errors are never rewritten automatically.
- **Watcher noise:** automatic sync now reacts only to Markdown files and continues to ignore backups.
- **Generated code exclusions:** semantic code indexing excludes `.next`, `.nuxt`, `node_modules`, `target`, `vendor`, `coverage`, `.git`, and `.rms-memory`; generic `build` and `dist` remain available unless ignored by the project itself.
- **C/C++ header ambiguity:** `.h` is deterministically indexed as C once; `.hpp`, `.hh`, and `.hxx` select C++.
- **Watcher generation marker flake:** duplicate-generation suppression now compares the precise completion timestamp stored in `.code-index.updated`, with filesystem `mtime` retained only for legacy markers. This avoids timestamp-resolution failures on GitHub Actions and networked filesystems.
- **Atomic Markdown writes:** `rms_write` `create` and `replace` now write and fsync a same-directory temporary file before atomically replacing the target and syncing its directory. This prevents a frontmatter-only or truncated vault file from becoming visible if a write is interrupted.

### Performance
- **Thread Pool Reduction:** ONNX `with_intra_threads(1)` (was 2) and tokio `worker_threads=2` (was 12). Per-process thread count cut from ~45 to ~6. Runtime verified: load avg 648 → 8.31 (-98.7%), CPU 380% → 0% idle across 3 IDE processes.
- **Real-project stress gate:** concurrent GeoMail, License Server, RMS Monitoring, and GeoTax Site reindexes completed; after restarting four IDEs, seven `serve` processes remained at `0.0%` CPU with no background reindex.

## [1.0.4] - 2026-07-12

### Fixed
- **Single Indexer instance:** Each watcher-triggered sync previously created a new `Indexer::new()` (loading ONNX model: 100-200MB RAM, 100-300ms). Now one `Arc<Mutex<Indexer>>` is created in `McpServer::run()` and shared between search handler and background sync. Eliminates N model reloads — idle CPU drops from ~380% to near-zero with 4 IDE processes.
- **Path-based mtime check:** `sync_vault` now skips parsing unchanged files using `get_file_timestamps()` (path-keyed timestamps from LanceDB `path` column). Previously every file was parsed on every sync — chicken-and-egg: `doc_id` for mtime check required frontmatter parsing.
- **Watcher `.bak` filter:** File watcher ignores Write-Guard snapshot files (`*.bak`), preventing self-triggering sync cycles.
- **Watcher trigger logging:** `tracing::info!` with triggering file path on each watcher event (previously silent).

## [1.0.3] - 2026-07-12

### Added
- **Generalized Scope Resolver (`--scope`):** String-based identifier system replacing path-only vault isolation. `blake3(identifier)` supports arbitrary scopes (`"thread:12345"`, `"lead:acme-corp"`) alongside filesystem paths. Unified `base_dir()/dbs/<hash>/` for all scopes — no regression for existing projects.
- **Caller Identity Tracking:** MCP `initialize` extracts `clientInfo.name` → `caller_id` in `AppContext`. `last_modified_by` reflects the actual editing client (Cursor, Claude Code, OpenCode).
- **Audit Metadata:** Five YAML frontmatter fields: `last_modified_by` (auto), `timestamp` (ISO 8601, updated per write), `created_at` (set once), `confidence` (0.0–1.0, LanceDB-indexed), `source` (free-text citation). All `Option` with `#[serde(skip_serializing_if)]` — no clutter for unset fields.
- **Confidence-Aware Search:** `rms_search` accepts `min_confidence`. Filter: `confidence IS NULL OR confidence >= X` — pre-migration records without confidence are always included. Agent guidance in tool description warns against starting with high thresholds.
- **Zero-Downtime Schema Migration:** `Store::open_table()` auto-adds `confidence` column via `NewColumnTransform::AllNulls` if missing. FTS index recreated. Race-condition safe. No manual `reindex`.
- **Project-Level Vault Pattern:** `docs/multi-scope-usage.md` — two-level architecture (product canon vs. thread episodes). Caller merges results client-side.
- **3-Agent Audit Completed:** Tester (44) + Reviewer (34) + Optimizer (16) findings. 94 total, cross-referenced into 11 fix groups. All critical/high bugs closed.

### Security
- **Path Traversal (3 vectors):** `is_safe_link()` in `link.rs` rejects absolute/`..` frontmatter paths. `resolve_vault_path()` in `tools/validation.rs` canonicalizes + validates symlink containment. Shared `validate_path()` uses `Path::components()` across read/write.
- **Panic-Free Database Layer:** 12 `unwrap()`/`panic!()` in `store.rs` replaced with `Context`-based `Result`. Server returns errors instead of crashing on schema mismatch.
- **Request Size Limit:** 1MB cap on stdin reads + search `limit` clamped to `min(100)`.
- **JSON-RPC Compliance:** Malformed requests return `-32700 Parse error`. Oversized requests return `-32700 Request too large`.

### Fixed
- **sync_vault timestamps:** `unwrap_or_default()` → explicit error log — no more mass-reindex on transient DB errors.
- **Sync error logging:** `let _ = sync_vault(...)` → `tracing::error!` — silent vault staleness eliminated.
- **Store init errors:** `Err(_e) => {}` → `tracing::error!` — LanceDB connection failures now visible.
- **File watcher channel:** `blocking_send` → `try_send` — prevents thread blocking under event flood.
- **Installer macOS unwrap:** `.to_str().unwrap()` → `.unwrap_or("")`.
- **Rules injector gitignore:** `unwrap_or_default()` → error-logged fallback — no silent overwrite.
- **Scope ≠ rootUri mismatch:** `scope: Option<String>` — `None` auto-detects from rootUri at connect time, restoring v1.0.2 behavior.
- **`rms_search` guidance:** Tool description warns against starting with high `min_confidence`.
- **SQL migration:** `CAST(NULL AS FLOAT)` → `AllNulls(ArrowSchema)` for guaranteed NULL.

### Changed
- **`CommandRunner` trait removed** — direct method calls on `Args` structs instead of trait dispatch. Depends on `--scope` via parameter.
- **`VectorStore` trait removed** — `search()` and `read_document()` made inherent `pub` methods on `Store`.
- **Shared `tools/response.rs`** — single `json_text_response()` replaces duplicate `json!({...})` across search/read/write.
- **Shared `tools/validation.rs`** — single `resolve_vault_path()` with symlink safety.
- **DRY vault dirs:** `create_vault_dirs()` — 3 copy-pasted sites → 1 function.
- **`Frontmatter`** extended, `SearchResult` carries `confidence`, codebase audit cleanups.

## [1.0.2] - 2026-07-08

### Security
- **Path Traversal Prevention:** `rms_read` and `rms_write` now reject paths containing `..` components, preventing escape from the vault directory.
- **LanceDB Filter Injection:** All filter strings in `store.rs` (`delete_document`, `read_document`) now escape single quotes via `escape_filter()`, preventing potential data corruption.

### Fixed
- **OpenCode MCP Payload Format:** Replaced hardcoded `if ide.name == "OpenCode"` branching with a `PayloadBuilder` dependency-injection architecture. The `opencode_payload` function now produces OpenCode's native `McpLocalConfig` schema (`{"type": "local", "command": [array], "enabled": true}`), which was previously missing the `type` field and using a string `command` instead of an array.
- **Zed JSONC Silent Skip:** The installer now falls back to `strip_json_comments()` when `serde_json::from_str` fails on config files containing `//` comments (e.g. Zed's `settings.json`). Previously, Zed configs were silently skipped. On parse failure, `tracing::warn!` now logs a clear diagnostic message.
- **Missing `enabled: true` for Standard Payload:** The `standard_payload` function now injects `"enabled": true` for all non-OpenCode IDEs. This is required by Zed's `context_servers` schema and is a harmless no-op for Claude, Cursor, and VSCode.
- **Hybrid Search Activated:** The LanceDB `search()` method now uses combined vector search + Tantivy full-text search (`FullTextSearchQuery`). Previously, only vector search was performed despite the FTS index being created. Falls back to vector-only gracefully if FTS index is unavailable.
- **Write `create` Mode:** Now correctly rejects overwriting existing files. Previously, `create` fell through to the catch-all `_` branch which behaved as a full overwrite.
- **`links_resolved` No Longer Stub:** Both `sync_vault` and `index_vault_full` now store actual normalized link paths in `links_resolved` instead of the placeholder `"[]"`.
- **Safe Unsafe:** Added `// SAFETY:` documentation comment for the `TMPDIR` environment variable override in `Indexer::new()`.

### Added
- **`rms-memory doctor` (Full Diagnostics):** Implements 5-point vault health check: directory structure, missing document IDs, broken cross-document links, LanceDB store accessibility, and registry coherence.
- **`rms-memory uninstall`:** New command to remove `rms-memory` entries from all discovered IDE configuration files. Uses `patcher::remove_key()` for safe JSONC-aware key removal with automatic `.bak` backups.
- **Graceful Shutdown:** Added `SIGINT`/`Ctrl+C` handler in `main.rs` via `tokio::signal::ctrl_c()`, ensuring clean log flush on exit instead of immediate process termination.
- **Zombie Process Prevention:** MCP server now signals background file-watcher tasks to stop when stdin closes (EOF on disconnect). `std::process::exit(0)` in `main.rs` guarantees the process terminates even if tokio runtime has lingering tasks.
- **llms.txt Export Compliance:** `export-llms` now generates a proper `llms.txt` spec format with clickable links, frontmatter-derived titles, and content summaries, in addition to the full vault contents section.

### Changed
- **Installer DI Architecture:** Introduced `PayloadBuilder` type alias (`fn(exe: &str) -> serde_json::Value`) and attached it to `IdeConfig` as a `build_payload` field. Adding a new IDE format no longer requires modifying `run_installer()` — just one line in `get_ide_registry()`.
- **ExportLlms Optimization:** Fixed double `find_markdown_files()` call — now computed once.

## [1.0.1] - 2026-07-07

### Added
- **crates.io Release Prep:** Configured `Cargo.toml` with `readme`, `documentation`, `homepage`, `keywords`, and `categories` metadata for official publication.
- **Library Target (`lib.rs`):** Exposed public API (`store`, `indexer`, `tools`, `workspace`, `document`) as a library crate, separating binary and library logic to support ecosystem consumption (v1.1+ Roadmap).
- **ROADMAP.md:** Added strategic roadmap tracking the transition to a Cargo Workspace ecosystem and multi-vault architecture.

### Fixed
- **CI/CD Build Arguments:** Removed outdated `--target` arguments from the GitHub Actions `release.yml` pipeline that were causing `cargo generate-rpm` to fail during cross-platform deb/rpm packaging.

## [1.0.0] - 2026-07-07 

### Fixed
- **MCP Initialization Bug:** Changed MCP workspace provisioning to fallback to the process's current working directory (`cwd`) when the IDE (like Zed) fails to pass a valid `rootUri` in the JSON-RPC `initialize` handshake. Furthermore, strict validation now rejects root paths (`/`) to entirely prevent the generation of orphaned `UnknownProject` vaults.
- **Config Directory Isolation:** Removed the `directories::ProjectDirs` abstraction which defaulted to messy system paths (e.g., `~/Library/Application Support/`). All configs, databases, and logs are now strictly bound to a cross-platform `~/.rms-memory/` directory to ensure clean disk usage.
- **Import Routing Categorization:** Fixed an issue where unmatched markdown files were erroneously dumped into `guides/`. They now default to `docs/`. Added strict mapping for `task.md`, `walkthrough.md`, `changelog`, `history` and `implementation_plan` to route directly to `artifacts/`.
- **Infinite Sync Loop Fix (CPU Hog):** Resolved a critical issue where the `notify` file watcher would recursively trigger itself indefinitely by ignoring changes to `.lancedb`, `store.json`, and `.log` files, ensuring 0% CPU consumption during idle times.
- **macOS Sandboxing Crashes:** `rms-memory install` now automatically copies a safe binary, builds entitlements (`disable-library-validation`), and runs `codesign` atomically to bypass macOS terminating the running process with `SIGKILL`.
- **Agent Rule Templates:** Updated all MCP injected templates (`general_mcp_guide.md`, `cursor_rules.md`, `claude_code_rules.md`, `zed_assistant_rules.md`) to explicitly use IDE-prefixed tools (`rms-memory_rms_search`) and document the `artifacts/`, `docs/`, and `api/` directories.
- **Repository Pollution:** Removed the generation of `.bak` files during agent rule injection (`rules_injector.rs`) to prevent flooding user workspaces with backup files.
- **Batched Vector Indexing (OOM Fix):** Replaced monolithic embedding calls with a batched chunking architecture (`batch_size = 32`) in `sync_vault` and `index_vault_full`. This entirely resolves extreme CPU/RAM spikes and process deadlocks (OOM) when indexing exceptionally large files, allowing the `fastembed` ONNX Runtime to efficiently ingest 100% of the file content without truncation.

### Changed
- **Default Vault Structure:** Vault initialization (`cli.rs`, `workspace.rs`) now explicitly creates `docs/` and `api/` directories alongside `rules/`, `decisions/`, `architecture/`, and `artifacts/`.

### Added
- **Monolith Refactoring & Dependency Injection:** Completely dismantled `cli.rs` and `mcp_server.rs` monoliths into modular components (`src/commands/` and `src/tools/`). Introduced `AppContext` for dependency injection of databases and models across the system.
- **MCP Stdio Server:** Full implementation of JSON-RPC protocol over standard I/O for `rms-memory_rms_read`, `rms-memory_rms_write`, and `rms-memory_rms_search` tooling.
- **Global Vault Registry:** Added `registry.toml` routing logic allowing the server to automatically detect the current code directory and isolate contextual documentation into a unified, secure system-level vault (`~/.rms-memory/vaults/ProjectName`).
- **Hybrid LanceDB Retrieval:** Deployed local embedded `LanceDB` (v0.31.0) configured with multi-threaded Vector Search and Tantivy FTS indices to guarantee zero-fail context hits.
- **Multilingual-E5-Small FastEmbed Pipeline:** Native ONNX AST embedding for dual-language (Russian & English) documentation support directly integrated into the ingest flow.
- **Semantic AST Markdown Chunking:** Precision boundary preservation (1500 chars limit) via `pulldown-cmark`. It attaches hierarchical headings to paragraphs and enforces smart sliding-window truncation for large code blocks.
- **Dynamic IDE Auto-Installer (`rms-memory install`):** Interactive recursive scanner spanning `~/.config/` and `~/Library/Application Support/` to auto-inject the `mcpServers` JSON object directly into Cursor, Zed, OpenCode, VS Code, and Claude Code configurations.
- **Rules-as-Code IDE Patching:** Non-destructive AST block-patching (`<!-- RMS-MEMORY-START -->`) to automatically inject contextual guide instructions into `.cursorrules`, `.claude/CLAUDE.md`, `.zed/assistant.md`, and `RMS_MEMORY_GUIDE.md`.
- **Dry-Run & System Auditing (`--dry-run`):** Execution previews for `install` and `init` commands to visualize JSON modifications and Markdown AST patches without corrupting host files. Generates automated `.bak` backups before any writes.
- **Background Incremental Sync (`rms-memory sync`):** Zero-latency startup sync task performing `Delete-then-Insert` vector replacement based on `mtime` bound metadata.
- **Garbage Collection (`rms-memory gc`):** Prunes orphaned LanceDB data caches matching deleted Vault boundaries.
- **LLMs.txt Export Hook:** Enables one-shot compilation of a project Vault into standard flat structures.
- **Linked Documents Architecture:** Introduced native support for "Link Files"—standard Markdown Vault entries containing a `link: <source_path>` frontmatter property. The LanceDB indexer, `read` and `write` endpoints seamlessly trace and operate on the original repository file while enforcing strict path constraints within the Vault directory structure.
- **Interactive Documentation Importer (`rms-memory import`):** Added a powerful CLI importer to scan project repositories for existing legacy documentation (`README.md`, `CLAUDE.md`, `.cursorrules`, `docs/`, `ADR/`). Features 5 user-selectable strategies including `Link Only` (creates zero-copy Link Files) and `Import & Organize` (deterministically categorizes files into the Vault).
- **Auto-Import Integration:** Added `--auto-import` flag to `rms-memory config` (`auto_import_strategy` in `registry.toml`). When `auto_add_projects` triggers in the background, the server can now silently resolve legacy documentation into the Vault using the pre-configured strategy without blocking the MCP connection.
- **Write-Guard Snapshotting:** Captures local `fs::copy` `.bak` state preservation automatically before an AI is permitted to execute JSON-RPC `.md` replace/append mutations.
- **Dedicated Telemetry Logging:** Integrated `tracing` streams routed directly to `~/.rms-memory/rms.log` shielding MCP stdio channels from standard output noise.

### Fixed
- **Safe Auto-Inject Default:** `auto-inject` configuration now defaults to `false`, preventing implicit modification of `.cursorrules`, `CLAUDE.md`, etc., upon first repository discovery without explicit user consent.
- **Write-Guard Rolling Backups:** Added `max_backups` parameter to prevent disk pollution. Ensures backup files are gracefully rotated and limited (default 5).
- **Embedding Dimension Safety:** Hardened `Store::init` to properly validate existing table schema dimension arrays against the current embedding model dimension. Returns a loud `INDEX_REBUILD_REQUIRED` error instead of a runtime vector search panic.
- **Dependency Inversion (DIP) & Testing:** Extracted `VectorStore` and `Embedder` traits from `McpServer`, establishing a robust Mock architecture for the JSON-RPC layer and cleanly eliminating LanceDB `RecordBatch` leaky abstractions.
- **Bug Fix**: Fixed server crash/early exit during `initialize` in strict sandboxes by routing `hf-hub` atomic download temp files to the `.rms-memory` cache directory instead of the system temp directory, preventing `Read-only file system` (os error 30) panics.
- **Bug Fix**: Fixed JSON-RPC stream corruption where background auto-initialization was writing `[INFO]` logs to `stdout` instead of using `tracing` or `stderr`, causing the MCP client to instantly disconnect the transport.

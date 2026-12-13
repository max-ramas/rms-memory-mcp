# Dialogs archive (`rms-memory dialogs`)

Collects AI-assistant dialogs that **already sit on your disk** into one archive tree, so a blocked
account, a lost laptop or a move to another machine does not lose the chain of reasoning behind a
project. It only reads files the tools wrote themselves. It does not intercept traffic, hook
processes or talk to any service. Nothing leaves the machine unless you sync the archive folder.

Off by default: nothing is collected until you run `rms-memory dialogs init`.

## Quick start

```
rms-memory dialogs init --encrypt          # archive in ~/dialogs-archive, config in ~/.rms-memory/dialogs/
rms-memory dialogs collect --index         # copy new sessions, then update the search index
rms-memory dialogs search "why we dropped the cloud sync"
rms-memory dialogs session claude-code/<project>/<file>.jsonl
```

## Sources

| Tool | Read from | How |
|---|---|---|
| Claude Code | `~/.claude/projects/**/*.jsonl` | file copy, append-aware |
| Codex | `~/.codex/sessions/**/rollout-*.jsonl` | file copy |
| Antigravity | `~/.gemini/antigravity/brain/<id>/` transcripts and plans, `conversations/<id>.db` | file copy; DB as a consistent snapshot |
| OpenCode | `opencode.db`, tables `session`, `message`, `part` only | readable JSONL export |
| Cursor | `state.vscdb`, keys `composerData:*` and `bubbleId:*` only | readable JSONL export |
| Zed | `threads.db`, table `threads` | readable JSON export |
| DeepSeek Harness | `~/.dsh/sessions/<project>/session-<id>/session.v4.jsonl.zstd` only | readable JSONL export (zstd decompressed; a session that is still being written is read up to its last complete frame) |

Never read: OpenCode `credential`/`account`/`control_account`/`auth.json`, Cursor `ItemTable`,
Gemini OAuth and credential files, DeepSeek Harness `~/.dsh/.credentials.yaml`. Only the paths above are opened (allow-list).

## Modes

| Mode | Collects | Exposed to an agent |
|---|---|---|
| `off` | no | no |
| `collect` (default after `init`) | yes | no |
| `collect-and-serve` | yes | yes: MCP tools `rms_dialogs_search`, `rms_dialogs_read` |

`rms-memory dialogs mode collect-and-serve`. In any other mode the two tools are not listed and
cannot be called. Their answers are marked as past conversation data, not instructions.

An encrypted archive is only served when the server has `RMS_DIALOGS_PASSPHRASE` in its environment
(a background server has no terminal to ask on); without it the tools answer that the archive is locked.

## Retention

The archive does not grow for ever: a session with no activity for **30 days** is removed from the
archive and from the search index. It is **on by default** and runs on the **1st of each month** (or
on the first `collect` run after it). The very first run only starts the clock, so nothing is deleted
right after `init` or an upgrade.

```
rms-memory dialogs retention                 # show the setting
rms-memory dialogs retention --days 90       # change the period
rms-memory dialogs retention --off           # keep everything (and --on to switch back)
rms-memory dialogs cleanup                   # dry run: what would be removed
rms-memory dialogs cleanup --apply           # remove it now
```

Config keys: `retention_enabled` (default `true`) and `retention_days` (default `30`).

Only the archive's own copies are removed; the files Claude Code, Codex, Cursor and the others keep
are never touched. Notes and rules in your vault are not part of this. A removed session is not
collected again unless it changes. If you keep the archive as a long-term backup, switch retention
off. With an encrypted archive and no `RMS_DIALOGS_PASSPHRASE`, a cleanup deletes the whole search
index instead of opening it; `dialogs index` rebuilds it.

## Archive and encryption

```
<archive>/<tool>/<project>/<name>.gNNNN.sNNNN[.age]   append-only segments of a generation
<archive>/.state.json   .index.db[.age]   .keys/identity.age
```

Every change appends only the new tail as the next segment; a rewritten source starts a new
generation (up to 5 kept); after 48 segments the file is compacted. Writes are atomic. Sources that
vanish are kept until retention removes them.

With `--encrypt` each segment and the search index are encrypted to an age X25519 public key, so the
background collector never needs your passphrase. The secret key is stored in `.keys/identity.age`
protected by your passphrase; it is needed to read, search, index and restore. File and project names,
sizes and times are not encrypted. Losing the passphrase makes the archive unreadable.

## Commands

```
dialogs init [--out DIR] [--encrypt]        dialogs mode off|collect|collect-and-serve
dialogs collect [--watch] [--interval 300] [--index]
dialogs index                               update the search index (user and assistant turns only)
dialogs search <words> [--tool T] [--project P] [--limit N]
dialogs session <tool/project/file>         one dialog as Markdown
dialogs status | read <file> [--generation N] | verify [--deep]
dialogs restore --to DIR | --native         native puts original files back, never overwriting
```

`RMS_DIALOGS_PASSPHRASE` skips the passphrase prompt (automation; do not keep it set permanently).
`RMS_DIALOGS_TIMING=1` prints time per source.

Restore: Claude Code, Codex and Antigravity keep original bytes (the tool can resume the session);
OpenCode, Cursor, Zed and DeepSeek Harness are readable exports (searchable, not resumable).

## Search index

Only what a person and an assistant said is indexed: tool output, reasoning and injected context are
left out. SQLite FTS5; with an encrypted archive the index is encrypted too and loaded into memory
for a query, so no plaintext of your dialogs is written to disk.

## Resources (measured, release build, 1632 sessions, 4.5 GB encrypted archive)

- First full pass (collect + index): 137 s, 55,031 turns, index 84 MB, peak 1.4 GB (the largest single session, a 409 MB Cursor export, is held in memory while it is encrypted).
- Background collector (`collect`, no passphrase): 50 MB peak, about 3 s per pass, 0.09 s when nothing changed; it does not unlock the key.
- Anything that unlocks the key (`read`, `session`, `search`, `index`, `restore`, `verify`, `collect --index` when sessions changed) pays about 550 MB and 1.3 s once per process: that is scrypt, a memory-hard key derivation by design, freed right after unlocking. Index update and search add up to about 300 MB while the index is in memory.
- No leak: 12 consecutive `--watch --index` passes returned to 9-26 MB between passes with no upward trend; open files stayed at 18.

## File permissions and the passphrase variable

Archive files and directories, the key file and the config are created owner-only (0600 / 0700) on unix; the temporary SQLite snapshot lives in a private 0700 directory and is removed right after use.

`RMS_DIALOGS_PASSPHRASE` is visible in the environment of the process that holds it (and to the same user via `ps eww`/`/proc`). Set it only for the MCP server entry that needs it, never in a shell profile.

## Limits

Many small segments for a session edited every minute until compaction; names are visible in
encrypted mode; no VS Code / Copilot Chat source yet; the index is not yet used by `rms_search` or the
graph (planned option "use dialogs in search and graph").

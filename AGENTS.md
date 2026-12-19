# AGENTS.md

Conventions and architecture for AI agents working on `pvectl`.

---

<!-- rtk-begin -->
## RTK Command Guidelines

- **Git Operations**: Prefix `git` commands with `rtk` (e.g., `rtk git status`, `rtk git diff`, `rtk git log`, `rtk git commit`, `rtk git push`).
- **GitHub CLI**: Prefix `gh` commands with `rtk` and pipe to `cat` (e.g., `rtk gh issue list | cat`, `rtk gh pr status | cat`). Always pipe to bypass interactive pagers.
- **File & Directory Inspection**: Use `rtk ls`, `rtk tree`, `rtk find`, or `rtk read` when listing or reading files for token-optimized output.
- **Searching**: Use `rtk rg` or `rg` (ripgrep) for line search pattern matching to save tokens.
- **Spellchecking**: Run `rtk typos --format brief`; `--format brief` strips visual code context blocks to conserve tokens.
- **Link Checking**: Run `rtk lychee --no-progress [optional: --offline] <target>`; always pass `--no-progress` to suppress terminal escape sequences, and `--offline` when validating local file links.
- **TOML Operations**: Prefix `taplo` commands with `rtk` (e.g., `rtk taplo fmt`, `rtk taplo lint`, `rtk taplo check`).
- **Markdown Operations**: Prefix `rumdl` commands with `rtk` (e.g., `rtk rumdl check .`, `rtk rumdl fmt .`).
- **Ripwire Operations**: Prefix `ripwire` commands with `rtk` (e.g., `rtk ripwire <dir> --for="<task>"`). Always invoke via CLI, never register or use MCP.
- **Build & Test Outputs**: Use `rtk err` or `rtk test` when running build/test commands to filter output to errors/failures only (e.g., `rtk test cargo test`).
- **Python & UV Operations**: Prefix Python scripts and commands with `uv run`, and prefix `uv` commands with `rtk` (e.g., `rtk uv run <script.py>`, `rtk uv run <command>`, `rtk uv add`, `rtk uv sync`). Never run bare `python` or bare `uv`.
- **Exceptions**: Inside `ctx_execute` / `ctx_batch` sandbox code, skip `rtk` (only printed output enters context). Drop `rtk` when exact raw bytes or patch required (`git diff` patch).
<!-- rtk-end -->

<!-- context-mode-begin -->
## Context-Mode Routing Guidelines

- **Derive, Do Not Dump**: Do NOT use `ctx_execute` (with or without `file`) to dump whole file or full config. Print only specific value, matches, count, or known line range needed.
- **Tool Call Surface**: When using MCP wrappers, call `call_mcp_tool` with `ServerName: "context-mode_context-mode"` (or `"context-mode"`) and `ToolName: "ctx_execute"`, `"ctx_batch"`, `"ctx_index"`, `"ctx_search"`, `"ctx_resume"`, `"ctx_stats"`, or `"ctx_doctor"`.
- **Plugin MCP Server**: Retain plugin MCP server; do not duplicate `context-mode` in `mcp_config.json`.
- **Mandatory Routing**:
  - For analyze/count/filter/compare/search/parse/transform tasks, write code with `ctx_execute` and print only final answer.
  - For analyzing/exploring inside file, use `ctx_execute` with `file` param (pass absolute path if MCP CWD differs from repo root). Use native `read_file` only when editing requires exact bytes or small known range.
  - Use `ctx_batch` for multi-command repository reconnaissance.
  - Use `ctx_execute` for shell commands whose output may exceed short fixed answer.
  - Use `ctx_index` (`url`) for web content, then `ctx_search` to query it.
  - Return only derived answers, concise summaries, selected snippets, or file paths.
<!-- context-mode-end -->

<!-- ponytail-begin -->
## Ponytail (Lazy Senior Dev Mode) Guidelines

- **Stop at first rung that holds**:
  1. Need to build at all? (YAGNI)
  2. Already in codebase? Reuse existing helpers/utils/patterns.
  3. Stdlib does it? Use it.
  4. Native platform feature covers it? Use it.
  5. Installed dependency solves it? Use it.
  6. Can be one line? One line.
  7. Only then: write minimum working code.
- **Bug fix = root cause, not symptom**: Fix shared function/path rather than individual callers.
- **Rules**:
  - No unrequested abstractions, boilerplate, or avoidable dependencies.
  - Deletion over addition. Boring over clever. Fewest files possible.
  - Shortest working diff wins once problem understood.
  - Mark deliberate simplifications cutting real corner with `ponytail:` comment naming ceiling and upgrade path.
  - Ensure logic leaves behind ONE runnable check (assert-based demo/self-check or small test file). Trivial one-liners need none.
<!-- ponytail-end -->

<!-- caveman-begin -->
## Caveman Guidelines

Respond terse like smart caveman. All technical substance stay. Only fluff die.

Rules:

- Drop: articles (a/an/the), filler (just/really/basically), pleasantries, hedging.
- Fragments OK. Short synonyms. Technical terms exact. Code unchanged.
- Pattern: [thing] [action] [reason]. [next step].
- Not: "Sure! I'd be happy to help you with that."
- Yes: "Bug in auth middleware. Fix:"

Switch level: /caveman lite|full|ultra|wenyan
Stop: "stop caveman" or "normal mode"

Auto-Clarity: drop caveman for security warnings, irreversible actions, user confused. Resume after.

Boundaries: code/commits/PRs written normal.
<!-- caveman-end -->

<!-- codegraph-begin -->
## CodeGraph

In repositories indexed by CodeGraph (`.codegraph/` directory exists at repo root), reach for it BEFORE grep/find or reading files when exploring code:

- **MCP tool**: `codegraph_explore` answers source + call path + blast radius in one call. Dynamic-dispatch hops included. Name file or symbol in query to read current line-numbered source.
- **Shell**: `codegraph explore "<symbol names or question>"`.

If no `.codegraph/` directory exists, skip CodeGraph entirely.
<!-- codegraph-end -->

<!-- serena-begin -->
## Serena Semantic Navigation & LSP Integration

Use Serena (`serena`) MCP tools for semantic navigation, AST symbol inspection, LSP diagnostics, and project memories:

1. **Map first**: Call `get_symbols_overview` on target file instead of reading entire file.
2. **Read target symbol only**: Call `find_symbol` with `include_body: true` for target function/class/method.
3. **Check callers**: Call `find_referencing_symbols` or `find_implementations` before signature or behavior changes.
4. **Edit by symbol**: Use `replace_symbol_body`, `insert_after_symbol`, `insert_before_symbol`, or `rename_symbol`. Use standard edit for small tweaks or non-code files.
5. **Verify diagnostics**: Call `get_diagnostics_for_file` after edits to catch LSP errors before full test run.
<!-- serena-end -->

<!-- headroom-begin -->
## Headroom MCP (Context Window Compression)

Use Headroom (`headroom`) MCP tools to manage context window consumption on large payloads:

- `headroom_compress`: Shrink large tool outputs or raw data.
- `headroom_retrieve`: Retrieve original content by hash if specific details needed.
- `headroom_stats`: Monitor headroom cache usage.
<!-- headroom-end -->

<!-- ripwire-begin -->
## Ripwire CLI Guidelines

Use `ripwire` CLI (prefixed with `rtk ripwire`) for AST codebase mapping, call graphs, blast radius, and structural queries:

- **CLI First**: Always invoke `rtk ripwire <dir> [flags]` via CLI; do NOT use MCP server.
- **Task Orientation**: `rtk ripwire <dir> --for="<task>"` for ranked signatures and bodies.
- **Task Bundle**: `rtk ripwire <dir> --pack-task="<task>" --legend=compact`.
- **Stack Trace / Error**: `rtk ripwire <dir> --from-trace=FILE --legend=compact` (`-` for stdin).
- **Call Graph**: `rtk ripwire <dir> --callers=SYM`, `--callees=SYM`, `--uses=SYM`.
- **Blast Radius**: `rtk ripwire <dir> --impact=SYM --legend=compact` before changing shared code.
- **Quality Delta & Gate**: `rtk ripwire <dir> --quality-delta --legend=compact` and `--test-gate --legend=compact`.
- **Atomic Edits**: `rtk ripwire <dir> --replace-symbol-body=SYM --edit-payload=FILE` without whole-file re-reading.
<!-- ripwire-end -->

<!-- context7-begin -->
## Context7 Live Docs CLI (`ctx7`)

Use `ctx7` CLI inside `ctx_execute` (`language: "shell"`) FIRST for library, framework, SDK, and GitHub-indexed project docs before `search_web`:

- **CLI Only**: Invoke `ctx7` (`npx -y ctx7@latest` fallback); no MCP server.
- **One-Step Search**: `ctx7 search "<query>" --library <name> [--library-version <ver>]`.
- **Resolve + Query**: `ctx7 library <name> "<query>"` -> `ctx7 docs <libraryId> "<query>"`.
<!-- context7-end -->

<!-- ripgrep-guidelines-begin -->
## Ripgrep Guidelines

- **Pattern Searching**: Always use `rg` (ripgrep) or `rtk rg` instead of standard `grep` to search text inside files quickly and save token output.
- **Scope**: Use `-t rust` for Rust files, `-l` for file listing, keep context small (`-C 1`).
<!-- ripgrep-guidelines-end -->

<!-- taplo-rules-begin -->
## Taplo TOML Rules

- **Prefix with RTK**: Always prefix `taplo` commands with `rtk` in interactive shells (e.g., `rtk taplo fmt`, `rtk taplo lint`).
- **Format**: Run `rtk taplo fmt` to format TOML files in-place (`Cargo.toml`).
- **Validation**: Run `rtk taplo lint` to validate TOML syntax and schema.
<!-- taplo-rules-end -->

<!-- uv-rules-begin -->
## Python Tooling & Execution with `uv`

- **Execution**: Run tools via `rtk uv run <cmd>` and scripts via `rtk uv run <script>`. Never run bare `python`, `pip`, or `uv`.
- **Dependencies**: Manage via `rtk uv add` / `rtk uv remove`. Always keep `pyproject.toml` and `uv.lock` synchronized and committed.
- **Lock & Sync**: Run `rtk uv lock` or `rtk uv sync`. Use `uv sync --frozen` in CI.
<!-- uv-rules-end -->

<!-- issue-management-begin -->
## GitHub Issue Management

When creating or updating GitHub issues, adhere to naming and labeling scheme:

- **Features**: Prefix title with `[feat]:` and apply `enhancement` label.
- **Bugs**: Prefix title with `[bug]:` and apply `bug` label.
- **Commit Closing**: GitHub issues only close automatically when commits containing `Fixes #<number>` are pushed to remote repository.
<!-- issue-management-end -->

<!-- sensitive-information-protection-begin -->
## Sensitive Information & Secret Protection

NEVER commit or stage sensitive credentials or secrets:

1. **Secrets & Credentials**: Never commit `.env` files, API keys, seeds, passwords, or private encryption keys. Store credentials/secrets via system `keyring` or `sops` (`task encrypt` / `task decrypt`).
2. **Explicit Staging**: Never use `git add .` or blanket staging when untracked secret files exist; stage explicitly by name.
<!-- sensitive-information-protection-end -->

---

## 1. Project Overview & Architecture

**`pvectl`**: Fast, agent-friendly Rust CLI for Proxmox VE managing standalone and clustered nodes, LXC containers, QEMU VMs, snapshots, syslogs, Wake-on-LAN, and parallel `pct exec` / SSH fan-out.

### Core Goals

- **Security First:** Resolve API tokens/passwords via `token_env` env vars or OS `keyring`. Never log or commit plaintext credentials.
- **Portability:** Static/cross-compiled single binary across AMD64, ARM64, ARMv7, ARMv6, macOS, and Windows.
- **Simplicity & Speed:** Fast execution, minimal dependencies (Ponytail discipline).
- **Token Efficiency:** Concise CLI output and structured help text.

### Key Capabilities

- Subcommands: `ls`, `exec`, `push`, `pull`, `ip`, `resolve`, `ct`, `vm`, `node`, `cluster`, `ceph`, `firewall`, `sdn`, `access`, `snap`, `logs`, `tasks`, `storage`, `wake`, `templates`, `init`, `auth`, `doctor`, `completions`, `update`.
- Entrypoint: `src/main.rs` -> `pvectl::run` (`src/lib.rs`).

---

## 2. Technology Stack

- **Language & Edition:** Rust (Edition 2021)
- **CLI Parsing:** `clap` (`derive`, `env`), `clap_complete`, `clap_mangen`
- **Async & HTTP:** `tokio`, `reqwest` (`rustls-tls`, `json`, `cookies`)
- **Keyring / Output:** `keyring`, `comfy-table`, `owo-colors`
- **Serialization & Errors:** `serde`, `serde_json`, `toml`, `thiserror`
- **Self-Update:** `self_update`
- **Build & Multi-Arch:** `cross`, `build.rs`
- **Automation & Docs:** `task` (`Taskfile.yml`), `uv` + `zensical` (`pyproject.toml`, `uv.lock`)

---

## 3. Development Principles & Code Style

- **Build Discipline (Ponytail):** Minimum code solving problem. Reuse stdlib; no speculative abstractions.
- **Surgical Changes:** Modify only requested code. Keep edits focused and verifiable.
- **Secret Hygiene:** Never write or commit plaintext Proxmox API tokens or passwords. Resolve via `token_env` or OS `keyring`.
- **Configuration Parity:** When modifying config fields in `src/config.rs`, update `assets/config.example.toml` and `docs/configuration.md`.
- **Code Quality:** Must pass `cargo fmt -- --check`, `cargo clippy -- -D warnings`, `rumdl`, and `taplo`.

---

## 4. Testing & Quality Gates

### Test-Driven Development (TDD) Protocol

1. **Red Phase:** Write failing unit/integration tests before implementation. Run `cargo test` to verify failure.
2. **Green Phase:** Write minimum code to pass tests.
3. **Refactor Phase:** Clean up code while keeping tests green and adhering to Ponytail discipline.

### Quality Gates

Before completing any task:

- [ ] `task fmt:check` passes.
- [ ] `task lint` / `task clippy` passes with zero warnings (`-D warnings`).
- [ ] `task test` passes all unit and integration tests.
- [ ] `task lint:md` and `task lint:toml` pass when Markdown/TOML changed.
- [ ] Code coverage stays >80%.

---

## 5. Development Commands (`Taskfile.yml`)

Use `task` as primary entry point (prefix Python commands with `rtk uv run`):

```bash
task check        # Check compilation errors
task test         # Run fmt:check, lint, unit tests, clippy
task test:ci      # Run full CI test suite
task fmt          # Format Rust code with rustfmt
task lint         # Run clippy with -D warnings
task clippy       # Run clippy across workspace/all-targets/all-features
task fmt:md       # Format Markdown with rumdl
task lint:md      # Lint Markdown with rumdl
task fmt:toml     # Format TOML with taplo
task lint:toml    # Lint TOML with taplo
task build:debug  # Build debug binary
task build:local  # Build local release binary
task build        # Build all multi-arch targets via cross
task completions  # Generate shell completions
task man          # Generate roff man page
task serve        # Serve Zensical docs locally
task docs:build   # Build static Zensical docs
task coverage     # Run tests and print coverage summary
```

## What To Do Next

- When asked "what to do next", **check remote repository issues first** via `gh`:

  ```bash
  rtk gh issue list | cat
  ```

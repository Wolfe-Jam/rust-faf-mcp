<!-- faf: rust-faf-mcp | Rust | mcp-server | RMCP — the Rust-native MCP server for FAF (Foundational AI-context Format). Single binary (about 5 MB), stdio transport. cargo install rust-faf-mcp. Built on the rmcp Rust MCP SDK + faf-rust-sdk. -->
<!-- mcp-name: one.faf/rust-faf-mcp -->


# rust-faf-mcp

**Persistent Project Context for Rust MCP clients. Native. Fast. cargo install**

⭐ [Star it on GitHub](https://github.com/Wolfe-Jam/rust-faf-mcp): bookmarks it for you, helps other devs find it too.

**The Your-Files-Stay-Yours Edition (v0.9.2)** — `one.faf/rust-faf-mcp` · **rmcp 3.10.0** (MCP Tier 1 foundation) · **faf-rust-sdk 3.1.1** (the same always-33 kernel `faf-wasm-sdk` uses) · solid cargo-native Rust MCP for Rust devs

**v0.9.2** — `skills/list` and `skills/get` now answer on the wire, as the Skills extension Beta specifies. 0.9.0's change still leads: `faf_sync` keeps your hand-written CLAUDE.md, refuses what it can't write safely, and says so. See [CHANGELOG](./CHANGELOG.md).

**FAF defines. AGENTS.md instructs. AI codes.**

> Stop re-explaining your project to every AI session. One `.faf` file holds your persistent project context. Every AI reads it once and knows what you're building.

[![Crates.io](https://img.shields.io/crates/v/rust-faf-mcp?style=flat-square)](https://crates.io/crates/rust-faf-mcp)
[![FAF Trophy 100%](https://img.shields.io/badge/FAF-%E2%9C%AA%20100%25-000000?labelColor=FF6B35)](https://faf.one)
[![Tests](https://img.shields.io/badge/tests-225%20passing-brightgreen?style=flat-square)](https://github.com/Wolfe-Jam/rust-faf-mcp)
[![IANA](https://img.shields.io/badge/IANA-registered-informational?style=flat-square)](https://www.iana.org/assignments/media-types/application/vnd.faf+yaml)
[![License](https://img.shields.io/crates/l/rust-faf-mcp?style=flat-square)](LICENSE)
[![Business card · Get yours →](https://wolfe-jam.github.io/agent-business-card/badge.svg)](https://wolfe-jam.github.io/agent-business-card/?repo=Wolfe-Jam/rust-faf-mcp)

Rust-native [MCP](https://modelcontextprotocol.io) (Model Context Protocol) server for [FAF](https://faf.one) — structured AI project context in YAML (`application/vnd.faf+yaml`). Single binary (about 5 MB), stdio transport. Built on [`rmcp`](https://crates.io/crates/rmcp) and [`faf-rust-sdk`](https://crates.io/crates/faf-rust-sdk).

## Quickstart

```bash
# Rust toolchain (install):
cargo install rust-faf-mcp --version 0.9.2

# No Rust (try — downloads GH Release binary for darwin/linux):
npx --yes rust-faf-mcp@0.9.2
```

Point an MCP client at the **pin**. A bare `rust-faf-mcp` on PATH may be an old Homebrew binary.

```bash
# Claude Code
claude mcp add faf -- npx --yes rust-faf-mcp@0.9.2
```

```jsonc
// Cursor, Claude Desktop, Windsurf — any client that reads mcpServers
{
  "mcpServers": {
    "faf": {
      "command": "npx",
      "args": ["--yes", "rust-faf-mcp@0.9.2"]
    }
  }
}
```

After `cargo install rust-faf-mcp --version 0.9.2`, `"command": "rust-faf-mcp"` is the install. Until you have proven that binary, use the npx pin.

No flags, no config files, no network listener. Pure stdio JSON-RPC.

Or via Homebrew (macOS, pre-built). If you already have it, upgrade — an old keg can sit on PATH as `rust-faf-mcp`:

```bash
brew update
brew install Wolfe-Jam/faf/rust-faf-mcp
# already installed:
brew upgrade Wolfe-Jam/faf/rust-faf-mcp
```

## One command, done forever

`faf_auto` runs **setup** if `project.faf` is missing (tree detection writes mechanical facts), then syncs `CLAUDE.md`. It does not rewrite an existing file. **Confirm setup (sweeps)** lists what setup occupied — walk it; not a second write-gate. Empty human slots stay empty until you state them.

```
faf_auto complete
━━━━━━━━━━━━━━━━━
Score: 0% → 25% (+25) ○ Red
Steps:
  1. Setup — created project.faf
  2. Created CLAUDE.md

Path: /home/user/my-api

Confirm setup (sweeps)
Walk these. Detection is already a fact. Not a second write-gate.
  project.name                  my-api
  project.type                  cli
  project.main_language         Rust
  project.version               0.1.0
  stack.build                   cargo
  …
Add Human Context to score 100. Run faf_go.
```

What it produces:

```yaml
# project.faf — written by faf_auto (rust-faf-mcp 0.9.0), excerpt
faf_version: "3.3"
project:
  name: "my-api"
  type: "cli"
  main_language: "Rust"
  version: "0.1.0"
instant_context:
  tech_stack: "Rust 2024"
  key_files:
    - "Cargo.toml"
    - "src/main.rs"
    - "README.md"
  commands:
    build: "cargo build"
    test: "cargo test"
stack:
  build: "cargo"
  frontend: slotignored
  …
```

Every AI agent reads this once and knows exactly what you're building. No 20-minute onboarding. No wrong assumptions.

## Tools

### Create & Detect

| Tool | What it does |
|------|-------------|
| `faf_auto` | Setup if missing, sync `CLAUDE.md`, score — Confirm setup (sweeps); does not invent 6Ws |
| `faf_init` | Setup: first write from the tree. Refuses if the file exists. Confirm setup (sweeps). 6Ws stay empty |
| `faf_go` | Table-of-8 + Confirm setup (sweeps). 6Ws score after ☑. Below 100: add Human Context. After 100: courtesy check every 30 days (90 max) |
| `faf_git` | Author `project.faf` from any GitHub repo URL — no clone needed. Uses the public GitHub API; returns the text, writes nothing |
| `faf_discover` | Walk up the directory tree to find the nearest `project.faf` |

### Score & Validate

| Tool | What it does |
|------|-------------|
| `faf_score` | Score AI-readiness 0-100% with field-level breakdown |
| `faf_sync` | Sync `project.faf` → `CLAUDE.md` (preserves existing content) |
| `faf_agents` | Author `AGENTS.md` from `project.faf` (non-destructive, preserves hand-written content) |

### Optimize

| Tool | What it does |
|------|-------------|
| `faf_read` | Parse and display `project.faf` contents |
| `faf_compress` | Compress `.faf` for token-limited contexts (`minimal` / `standard` / `full`) |
| `faf_tokens` | Estimate token count at each compression level |

### Lineage

| Tool | What it does |
|------|-------------|
| `faf_dna` | Your FAF DNA journey from `.faf-dna`: Birth DNA to now, with history. `faf_init` births it, `faf_auto` records growth — the same file as faf-cli |

Every tool declares MCP annotations: `faf_read`, `faf_score`, `faf_compress`, `faf_discover`, `faf_tokens`, `faf_dna` and `faf_git` are read-only; the writers are non-destructive; only `faf_git` reaches the network.

`faf_init` will not overwrite an existing file. Setup occupies mechanical facts; Confirm setup (sweeps) is the walk. Empty human slots stay empty until `faf_go`.

## Architecture

```
src/
├── main.rs      # ~20 lines — tokio entry, rmcp stdio transport
├── server.rs    # FafServer: #[tool_router], ServerHandler, resources
└── tools.rs     # Business logic — tools as pure functions returning Value
```

- **Runtime**: `tokio` single-threaded (`current_thread`)
- **HTTP**: `reqwest` async (only used by `faf_git` for GitHub API)
- **SDK**: `faf-rust-sdk` **3.1** (Cargo pin — the facade over `faf-kernel`/`faf-fafb` in [faf-rust](https://github.com/Wolfe-Jam/faf-rust); `score()` for the always-33 number, `validate()` for structural checks only)
- **Server**: **`rmcp` 3.0.1** with `#[tool_router]` / `#[tool_handler]` — JSON-RPC, JSON Schema from the param types, stdio transport (Tier-1 assessed SDK cut)

Tools return `serde_json::Value`. The server adapts them to `Result<String, String>` for rmcp's `IntoCallToolResult`.

## Testing

225 tests (154 integration + 71 unit):

```bash
cargo test    # runs all 225

# Full ship bar (same gates as GitHub CI — run before push)
bash scripts/ci.sh
# Optional: block push on red CI twin
bash scripts/install-hooks.sh

# MCP conformance suite, Skills scenarios (SEP-2640): the same handlers over HTTP,
# because the suite reaches servers by URL (the released server is stdio only)
cargo run --example conformance_http &
npx -y @modelcontextprotocol/conformance@0.2.0-alpha.12 server \
  --url http://127.0.0.1:8001/mcp --scenario sep-2640-skills-enumeration
```

| File | Tests | Coverage |
|------|-------|----------|
| `mcp_protocol.rs` | 11 | Init handshake, tools/list, tool annotations, resources, schema validation, ID preservation |
| `tools_functional.rs` | 37 | Tools — happy path, error paths, language detection, faf_go |
| `tier1_security.rs` | 12 | Path traversal, null bytes, shell injection, oversized input, malformed JSON |
| `tier2_engine.rs` | 37 | Corrupt YAML, sync replacement, pipelines, dual manifests, legacy filenames, direct paths |
| `tier3_edge_cases.rs` | 10 | Unicode, CJK, score boundaries, unknown fields, GitHub URL parsing |
| `tier4_aero.rs` | 22 | Manifest structure, version sync, server.json, context block, manifest-server cross-validation |
| `wjttc_setup.rs` | 16 | Setup / Confirm setup (sweeps) — BRAKE · ENGINE · AERO · TYRE · PIT |
| `skills_wire.rs` | 2 | Skills extension (Beta) on the wire: `skills/list`, `skills/get`, reading `skill://` against size + digest, `-32602` for unknown URIs; other resources unchanged |
| `wjttc_faf_dna.rs` | 7 | `.faf-dna` lineage — `faf_init` birth, `faf_auto` growth, `faf_dna`, faf-cli's lines |
| `src` unit | 71 | setup sweep, skills digest, `agents::`, `inject::`, intent, app-type, `dna::` lineage + faf-cli fixtures |

Tests spawn the compiled binary as a subprocess and communicate via stdin/stdout JSON-RPC — true integration tests against the real server.

## FAF Ecosystem

One format, every AI platform.

| Package | Platform | Registry |
|---------|----------|----------|
| **rust-faf-mcp** | **Rust** | **crates.io** |
| [claude-faf-mcp](https://npmjs.com/package/claude-faf-mcp) | Anthropic | npm + MCP #2759 |
| [gemini-faf-mcp](https://pypi.org/project/gemini-faf-mcp/) | Google | PyPI |
| [grok-faf-mcp](https://npmjs.com/package/grok-faf-mcp) | xAI | npm |
| [faf-cli](https://npmjs.com/package/faf-cli) | Universal | npm |

## Build from source

```bash
git clone https://github.com/Wolfe-Jam/rust-faf-mcp
cd rust-faf-mcp
cargo build --release
# Binary at target/release/rust-faf-mcp (about 5 MB)
```

**Edition**: 2024 | **LTO**: enabled | **Strip**: symbols

If `rust-faf-mcp` has been useful, consider starring the repo — it helps others find it.

## Links

- [crates.io/crates/rust-faf-mcp](https://crates.io/crates/rust-faf-mcp)
- [npmjs.com/package/rust-faf-mcp](https://www.npmjs.com/package/rust-faf-mcp) — `npx --yes rust-faf-mcp@0.9.2` (no Rust toolchain; downloads GH Release binary)

- [Dual-package publish guide](https://github.com/Wolfe-Jam/mcp-better/blob/main/docs/DUAL-PACKAGE-RUST-MCP.md) — cargo + npm (this server is the product example)
- [docs/DUAL-PACKAGE.md](./docs/DUAL-PACKAGE.md) — pointer + OIDC docs for this repo
- [docs/SKILLS-OVER-MCP.md](./docs/SKILLS-OVER-MCP.md) — J1 Agent Skill `faf-context` (native `skills/list` · `skills/get` · size + digest)
- [faf-rust-sdk](https://crates.io/crates/faf-rust-sdk) — the parser this depends on
- [faf.one](https://faf.one) — FAF home
- [IANA registration](https://www.iana.org/assignments/media-types/application/vnd.faf+yaml) — `application/vnd.faf+yaml`
- MCP Registry name: `mcp-name: one.faf/rust-faf-mcp`
- [CHANGELOG](CHANGELOG.md)

## Citation

If you use `rust-faf-mcp` or the `.faf` / `.fafa` formats in research or production, please cite the format papers:

> Wolfe, J. (2025). *Format-Driven AI Context Architecture: The .faf Standard for Persistent Project Understanding*. Zenodo. https://doi.org/10.5281/zenodo.18251362

> Wolfe, J. (2026). *Why Agents Need a Passport: .fafa — Portable Identity for the Agentic Era*. Zenodo. https://doi.org/10.5281/zenodo.21951641

## License

MIT

---

Built by [@wolfe_jam](https://x.com/wolfe_jam) | [wolfejam.dev](https://wolfejam.dev)

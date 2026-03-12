# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Workspace Overview

Cargo workspace containing multiple MCP (Model Context Protocol) servers built with `rmcp`. All servers use STDIO transport and `current_thread` tokio runtime.

| Member | Tool | External deps |
|---|---|---|
| `mcp-online-search` | `web_search` — LLM-powered online research | `async-openai` (OpenAI-compatible API) |
| `mcp-sequential-thinking` | `sequentialthinking` — chain-of-thought reasoning | None (pure local state) |

## Build & Development

```bash
cargo build                              # all members, debug
cargo build --release                    # all members, release
cargo build -p mcp-online-search         # single member
cargo clippy                             # lint all
cargo fmt                                # format all
cargo test                               # run tests (none currently)
```

## Workspace Configuration

- `Cargo.toml` at root defines `workspace.package` (version, edition, authors) inherited by members via `version.workspace = true` etc.
- Release profile: `opt-level = 3`, `lto = true`, `strip = true`.

## Shared Patterns (rmcp)

All servers follow the same structure:

- **`rmcp`** macros (`#[tool_router]`, `#[tool]`, `#[tool_handler]`) generate MCP tool registration and dispatch. The server struct must hold a `ToolRouter<Self>` field populated by `Self::tool_router()`.
- **`schemars`** is re-exported by `rmcp` 1.2 — no direct dependency needed. Use `rmcp::schemars` for `JsonSchema` derives.
- Tool parameter structs derive `serde::Deserialize` and `schemars::JsonSchema`, extracted via `Parameters<T>` wrapper.
- Tool methods return `Result<CallToolResult, rmcp::ErrorData>`. Use `CallToolResult::success(vec![Content::text(...)])`.
- All servers use `#[tokio::main(flavor = "current_thread")]` — STDIO supports concurrent JSON-RPC requests via multiplexing; async tasks interleave at `.await` points.
- Logging goes to stderr (`with_writer(std::io::stderr)`) since stdout is the MCP transport channel.
- Tokio features minimized to `macros`, `rt`, `io-std` — other crates unify additional features via Cargo.

## mcp-online-search specifics

- Uses `async-openai` 0.33 with `chat-completion` feature. Types live under `types::chat::`.
- `Client<OpenAIConfig>` with configurable base URL for any OpenAI-compatible API.
- System prompt is a `static &str`. LLM response extracted via `into_iter().next()` (move, not clone).
- Env vars: `LLM_API_KEY` (required), `LLM_BASE_URL`, `LLM_MODEL`.

## mcp-sequential-thinking specifics

- Reimplements `example/src/sequentialthinking/` (TypeScript) in Rust.
- Stateful: `Arc<Mutex<ThinkingState>>` holds thought history and branch map.
- Tool is sync (no async work) — lock held briefly, dropped before JSON serialization.
- Input moved into history (not cloned); cloned only when storing to a branch.
- Thought logging uses `eprintln!` with box-drawing characters (not tracing) to match TS `console.error` behavior.
- Env var: `DISABLE_THOUGHT_LOGGING` to suppress stderr output.

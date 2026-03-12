# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

MCP (Model Context Protocol) server that exposes a `web_search` tool for LLM-powered online research. It connects to any OpenAI-compatible API (default: Perplexity) and returns structured markdown responses with sources. Communicates via STDIO transport — runs as a subprocess.

## Build & Development

```bash
cargo build              # debug build
cargo build --release    # release build
cargo clippy             # lint
cargo fmt                # format
cargo test               # run tests (none currently)
```

## Required Environment Variables

- `LLM_API_KEY` — API key (required)
- `LLM_BASE_URL` — API endpoint (default: `https://api.perplexity.ai`)
- `LLM_MODEL` — model name (default: `sonar-pro`)

Logging is controlled via `RUST_LOG` (default: INFO). All logs go to stderr since stdout is the MCP transport channel.

## Architecture

Single-file binary (`src/main.rs`) with one struct `OnlineSearchAgent` that implements both the MCP server handler and tool routing:

- **`rmcp`** macros (`#[tool_router]`, `#[tool]`, `#[tool_handler]`) generate the MCP tool registration and dispatch. The struct must hold a `ToolRouter<Self>` field populated by `Self::tool_router()`.
- **`async-openai`** `Client<OpenAIConfig>` handles the LLM API call. Uses the Chat Completions API via `client.chat().create(request)`. In v0.33, types live under `types::chat::` and require the `chat-completion` feature flag.
- **`schemars`** is re-exported by `rmcp` (v1.2) — no direct dependency needed. Use `rmcp::schemars` for `JsonSchema` derives on tool parameter structs.
- Server serves over `rmcp::transport::stdio()` and blocks on `service.waiting().await`.
- Uses `current_thread` tokio runtime — STDIO transport supports concurrent requests via JSON-RPC multiplexing, and async tasks interleave at `.await` points. Multi-threaded runtime is unnecessary since all work is I/O-bound (waiting on LLM API calls).
- The system prompt is a `static &str` to avoid per-call allocation.
- Tokio features are minimized to `macros`, `rt`, `io-std` — other crates pull in additional features they need via Cargo feature unification.

## Key Conventions

- Tool parameter structs derive `serde::Deserialize` and `schemars::JsonSchema`, extracted via `Parameters<T>` wrapper.
- Tool methods return `Result<CallToolResult, rmcp::ErrorData>`. Use `CallToolResult::success(vec![Content::text(...)])` for responses.
- The system prompt instructs the LLM to respond in a fixed markdown structure (Summary / Details / Sources) so output is parseable by downstream AI agents.

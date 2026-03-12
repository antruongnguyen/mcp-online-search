# Online Search Agent

An MCP (Model Context Protocol) server that provides web search and research capabilities through any OpenAI-compatible LLM with internet access, such as [Perplexity](https://www.perplexity.ai/).

## Features

- **`web_search` tool** — accepts a natural language query and returns structured markdown with a summary, detailed findings, and numbered source URLs
- Works with any OpenAI-compatible API (Perplexity, OpenRouter, etc.)
- STDIO transport for seamless integration with MCP clients (supports concurrent requests via JSON-RPC multiplexing)
- Responses are structured for consumption by AI agents in multi-step workflows
- Lightweight single-threaded async runtime — optimized for I/O-bound workloads

## Build

```bash
# Format code
cargo fmt

# Install the CLI tool globally (optional)
cargo install --path .

# Build the binary
cargo build --release
```

The binary is output to `target/release/mcp-online-search`.

## Configuration

| Environment Variable | Required | Default                     | Description                                  |
|----------------------|----------|-----------------------------|----------------------------------------------|
| `LLM_API_KEY`        | Yes      | —                           | API key for the LLM provider                 |
| `LLM_BASE_URL`       | No       | `https://api.perplexity.ai` | Base URL of the OpenAI-compatible API        |
| `LLM_MODEL`          | No       | `sonar-pro`                 | Model name to use                            |
| `RUST_LOG`           | No       | `info`                      | Log level (`debug`, `info`, `warn`, `error`) |

## Usage

### Claude Desktop

Add to your `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "online-search": {
      "command": "/path/to/mcp-online-search",
      "env": {
        "LLM_API_KEY": "pplx-xxxxxxxxxxxx"
      }
    }
  }
}
```

### Claude Code

Add to your Claude Code MCP settings:

```json
{
  "mcpServers": {
    "online-search": {
      "command": "/path/to/mcp-online-search",
      "env": {
        "LLM_API_KEY": "pplx-xxxxxxxxxxxx"
      }
    }
  }
}
```

### Custom base URL and model

To use a different OpenAI-compatible provider:

```json
{
  "mcpServers": {
    "online-search": {
      "command": "/path/to/mcp-online-search",
      "env": {
        "LLM_API_KEY": "your-api-key",
        "LLM_BASE_URL": "https://openrouter.ai/api/v1",
        "LLM_MODEL": "perplexity/sonar-pro"
      }
    }
  }
}
```

## Response Format

The `web_search` tool returns markdown with a consistent structure:

```markdown
## Summary
A concise overview of the findings.

## Details
The main body of the research with headings, bullet points, and specifics.

## Sources
1. [Title](https://example.com)
2. [Title](https://example.com)
```

## Tech Stack

- [rmcp](https://github.com/modelcontextprotocol/rust-sdk) — MCP Rust SDK for server implementation
- [async-openai](https://github.com/64bit/async-openai) — OpenAI-compatible API client
- [tokio](https://tokio.rs/) — async runtime

## License

MIT

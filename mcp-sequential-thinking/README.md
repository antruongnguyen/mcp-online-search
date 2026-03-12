# Sequential Thinking Server

An MCP (Model Context Protocol) server that provides a structured tool for dynamic, reflective problem-solving through sequential thinking. Rust reimplementation of the [original TypeScript server](https://github.com/modelcontextprotocol/servers/tree/main/src/sequentialthinking), optimized for low resource usage.

## Features

- **`sequentialthinking` tool** — a chain-of-thought reasoning tool that tracks thought history with branching and revision support
- Maintains state across calls — thought history and named branches persist for the session
- Box-drawing formatted thought logging to stderr for debugging
- Single-threaded async runtime — minimal memory footprint
- STDIO transport for seamless integration with MCP clients

## Build

```bash
cargo build -p mcp-sequential-thinking --release
```

The binary is output to `target/release/mcp-sequential-thinking`.

## Configuration

| Environment Variable      | Required | Default | Description                                            |
|---------------------------|----------|---------|--------------------------------------------------------|
| `DISABLE_THOUGHT_LOGGING` | No       | `false` | Set to `true` to suppress thought box output on stderr |
| `RUST_LOG`                | No       | `info`  | Log level (`debug`, `info`, `warn`, `error`)           |

No API keys or external services needed — all processing is local.

## Usage

### Claude Desktop

Add to your `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "sequential-thinking": {
      "command": "/path/to/mcp-sequential-thinking"
    }
  }
}
```

### Claude Code

Add to your Claude Code MCP settings:

```json
{
  "mcpServers": {
    "sequential-thinking": {
      "command": "/path/to/mcp-sequential-thinking"
    }
  }
}
```

## Tool Parameters

| Parameter           | Type    | Required | Description                                  |
|---------------------|---------|----------|----------------------------------------------|
| `thought`           | string  | Yes      | Your current thinking step                   |
| `nextThoughtNeeded` | boolean | Yes      | Whether another thought step is needed       |
| `thoughtNumber`     | integer | Yes      | Current thought number (1-based)             |
| `totalThoughts`     | integer | Yes      | Estimated total thoughts needed (adjustable) |
| `isRevision`        | boolean | No       | Whether this revises previous thinking       |
| `revisesThought`    | integer | No       | Which thought number is being reconsidered   |
| `branchFromThought` | integer | No       | Branching point thought number               |
| `branchId`          | string  | No       | Branch identifier                            |
| `needsMoreThoughts` | boolean | No       | Signal that more thoughts are needed         |

## Response Format

Each call returns JSON with the current state:

```json
{
  "thoughtNumber": 3,
  "totalThoughts": 5,
  "nextThoughtNeeded": true,
  "branches": ["alternative-approach"],
  "thoughtHistoryLength": 3
}
```

## Tech Stack

- [rmcp](https://github.com/modelcontextprotocol/rust-sdk) — MCP Rust SDK for server implementation
- [tokio](https://tokio.rs/) — async runtime (single-threaded)

## License

MIT

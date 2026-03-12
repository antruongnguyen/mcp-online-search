use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Content, Implementation, ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Serialize;
use std::{collections::HashMap, env, sync::Mutex};

// --- Input schema ---

#[derive(Debug, Clone, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
struct ThoughtInput {
    /// Your current thinking step
    #[schemars(description = "Your current thinking step")]
    thought: String,

    /// Whether another thought step is needed
    #[schemars(description = "Whether another thought step is needed")]
    next_thought_needed: bool,

    /// Current thought number
    #[schemars(description = "Current thought number (numeric value, e.g., 1, 2, 3)")]
    thought_number: u32,

    /// Estimated total thoughts needed
    #[schemars(description = "Estimated total thoughts needed (numeric value, e.g., 5, 10)")]
    total_thoughts: u32,

    /// Whether this revises previous thinking
    #[schemars(description = "Whether this revises previous thinking")]
    is_revision: Option<bool>,

    /// Which thought is being reconsidered
    #[schemars(description = "Which thought is being reconsidered")]
    revises_thought: Option<u32>,

    /// Branching point thought number
    #[schemars(description = "Branching point thought number")]
    branch_from_thought: Option<u32>,

    /// Branch identifier
    #[schemars(description = "Branch identifier")]
    branch_id: Option<String>,

    /// If more thoughts are needed
    #[schemars(description = "If more thoughts are needed")]
    #[allow(dead_code)]
    needs_more_thoughts: Option<bool>,
}

// --- Output schema ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ThoughtResponse {
    thought_number: u32,
    total_thoughts: u32,
    next_thought_needed: bool,
    branches: Vec<String>,
    thought_history_length: usize,
}

// --- State ---

#[derive(Default)]
struct ThinkingState {
    history: Vec<ThoughtInput>,
    branches: HashMap<String, Vec<ThoughtInput>>,
}

// --- Server ---

#[derive(Clone)]
struct SequentialThinkingServer {
    tool_router: ToolRouter<Self>,
    state: std::sync::Arc<Mutex<ThinkingState>>,
    disable_logging: bool,
}

#[tool_router]
impl SequentialThinkingServer {
    fn new() -> Self {
        let disable_logging = env::var("DISABLE_THOUGHT_LOGGING")
            .map(|v| v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        Self {
            tool_router: Self::tool_router(),
            state: Default::default(),
            disable_logging,
        }
    }

    #[tool(
        description = "A detailed tool for dynamic and reflective problem-solving through thoughts. \
This tool helps analyze problems through a flexible thinking process that can adapt and evolve. \
Each thought can build on, question, or revise previous insights as understanding deepens.\n\n\
When to use this tool:\n\
- Breaking down complex problems into steps\n\
- Planning and design with room for revision\n\
- Analysis that might need course correction\n\
- Problems where the full scope might not be clear initially\n\
- Problems that require a multi-step solution\n\
- Tasks that need to maintain context over multiple steps\n\
- Situations where irrelevant information needs to be filtered out\n\n\
Key features:\n\
- You can adjust total_thoughts up or down as you progress\n\
- You can question or revise previous thoughts\n\
- You can add more thoughts even after reaching what seemed like the end\n\
- You can express uncertainty and explore alternative approaches\n\
- Not every thought needs to build linearly - you can branch or backtrack\n\
- Generates a solution hypothesis\n\
- Verifies the hypothesis based on the Chain of Thought steps\n\
- Repeats the process until satisfied\n\
- Provides a correct answer\n\n\
Parameters explained:\n\
- thought: Your current thinking step, which can include regular analytical steps, revisions of previous thoughts, questions about previous decisions, realizations about needing more analysis, changes in approach, hypothesis generation, and hypothesis verification\n\
- nextThoughtNeeded: True if you need more thinking, even if at what seemed like the end\n\
- thoughtNumber: Current number in sequence (can go beyond initial total if needed)\n\
- totalThoughts: Current estimate of thoughts needed (can be adjusted up/down)\n\
- isRevision: A boolean indicating if this thought revises previous thinking\n\
- revisesThought: If isRevision is true, which thought number is being reconsidered\n\
- branchFromThought: If branching, which thought number is the branching point\n\
- branchId: Identifier for the current branch (if any)\n\
- needsMoreThoughts: If reaching end but realizing more thoughts needed\n\n\
You should:\n\
1. Start with an initial estimate of needed thoughts, but be ready to adjust\n\
2. Feel free to question or revise previous thoughts\n\
3. Don't hesitate to add more thoughts if needed, even at the end\n\
4. Express uncertainty when present\n\
5. Mark thoughts that revise previous thinking or branch into new paths\n\
6. Ignore information that is irrelevant to the current step\n\
7. Generate a solution hypothesis when appropriate\n\
8. Verify the hypothesis based on the Chain of Thought steps\n\
9. Repeat the process until satisfied with the solution\n\
10. Provide a single, ideally correct answer as the final output\n\
11. Only set nextThoughtNeeded to false when truly done and a satisfactory answer is reached"
    )]
    fn sequentialthinking(
        &self,
        Parameters(mut input): Parameters<ThoughtInput>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        // Adjust totalThoughts if thoughtNumber exceeds it
        if input.thought_number > input.total_thoughts {
            input.total_thoughts = input.thought_number;
        }

        // Log to stderr BEFORE acquiring the lock (matches TS console.error behavior)
        if !self.disable_logging {
            format_thought(&input);
        }

        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());

        // Track branch — clone only when needed for branch storage
        let needs_branch = input.branch_from_thought.is_some() && input.branch_id.is_some();
        if needs_branch {
            let branch_id = input.branch_id.as_ref().unwrap();
            state
                .branches
                .entry(branch_id.clone())
                .or_default()
                .push(input.clone());
        }

        // Extract scalars before moving input into history
        let thought_number = input.thought_number;
        let total_thoughts = input.total_thoughts;
        let next_thought_needed = input.next_thought_needed;

        // Move into history — no clone needed
        state.history.push(input);

        let response = ThoughtResponse {
            thought_number,
            total_thoughts,
            next_thought_needed,
            branches: state.branches.keys().cloned().collect(),
            thought_history_length: state.history.len(),
        };

        // Release lock before serialization
        drop(state);

        let json = serde_json::to_string_pretty(&response).map_err(|e| {
            rmcp::ErrorData::internal_error(format!("Serialization failed: {e}"), None)
        })?;

        Ok(CallToolResult::success(vec![Content::text(json)]))
    }
}

/// Format and print a thought to stderr using box-drawing characters,
/// matching the original TypeScript formatThought output.
fn format_thought(input: &ThoughtInput) {
    let (prefix, context) = if input.is_revision.unwrap_or(false) {
        (
            "Revision",
            format!(" (revising thought {})", input.revises_thought.unwrap_or(0)),
        )
    } else if let Some(from) = input.branch_from_thought {
        (
            "Branch",
            format!(
                " (from thought {}, ID: {})",
                from,
                input.branch_id.as_deref().unwrap_or("?")
            ),
        )
    } else {
        ("Thought", String::new())
    };

    let header = format!(
        "{prefix} {}/{}{}",
        input.thought_number, input.total_thoughts, context
    );
    let width = header.len().max(input.thought.len()) + 4;
    let pad = width - 2;
    let border: String = "\u{2500}".repeat(width);

    eprintln!(
        "\n\u{250c}{border}\u{2510}\n\
         \u{2502} {header:<pad$} \u{2502}\n\
         \u{251c}{border}\u{2524}\n\
         \u{2502} {thought:<pad$} \u{2502}\n\
         \u{2514}{border}\u{2518}",
        border = border,
        header = header,
        thought = input.thought,
        pad = pad,
    );
}

#[tool_handler]
impl ServerHandler for SequentialThinkingServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "sequential-thinking-server",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "A server for dynamic and reflective problem-solving through sequential thinking. \
                 Use the sequentialthinking tool to break down complex problems into a chain of thoughts \
                 that can branch, revise, and adapt as understanding deepens."
                    .to_string(),
            )
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    tracing::info!("Starting Sequential Thinking MCP server");

    let server = SequentialThinkingServer::new();
    let service = server.serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}

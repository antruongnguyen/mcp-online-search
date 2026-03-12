use async_openai::{
    Client,
    config::OpenAIConfig,
    types::chat::{
        ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
        CreateChatCompletionRequestArgs,
    },
};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Content, Implementation, ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use std::env;

static SYSTEM_PROMPT: &str = "\
You are a research assistant with live web search capabilities.

Your task is to research the user's query thoroughly and return a well-structured response.

## Response format

Always respond in **markdown** with the following structure:

## Summary
A concise overview of the findings (2-3 sentences).

## Details
The main body of the research. Use headings, bullet points, and code blocks as appropriate.
Present information clearly so that an AI agent can parse and act on it.

## Sources
A numbered list of source URLs that support the findings. Format each as:
1. [Title or description](URL)

## Response guidelines

- Be accurate and factual. Do not fabricate information.
- Include specific data points, dates, version numbers, and names when available.
- When comparing options, use tables or structured lists.
- If the query is ambiguous, address the most likely interpretation and note alternatives.
- Always provide source URLs. If no sources are available, state that explicitly.";

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct SearchRequest {
    /// The search query to send to the LLM.
    #[schemars(description = "The search query to send to the LLM")]
    query: String,
}

#[derive(Clone)]
struct OnlineSearchAgent {
    tool_router: ToolRouter<Self>,
    client: Client<OpenAIConfig>,
    model: String,
}

#[tool_router]
impl OnlineSearchAgent {
    fn new(client: Client<OpenAIConfig>, model: String) -> Self {
        Self {
            tool_router: Self::tool_router(),
            client,
            model,
        }
    }

    #[tool(
        description = "Search and research the web using an LLM with online search capabilities. \
        Accepts a natural language query and returns a structured markdown response synthesized from live web results. \
        The response includes a summary of findings, key details, and a list of source URLs for reference. \
        Use this tool to gather up-to-date information, verify facts, research topics, or collect sources for further analysis."
    )]
    async fn web_search(
        &self,
        Parameters(SearchRequest { query }): Parameters<SearchRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        tracing::info!(query = %query, "Performing web search");

        let request = CreateChatCompletionRequestArgs::default()
            .model(&self.model)
            .messages(vec![
                ChatCompletionRequestSystemMessageArgs::default()
                    .content(SYSTEM_PROMPT)
                    .build()
                    .map_err(|e| {
                        rmcp::ErrorData::internal_error(
                            format!("Failed to build system message: {e}"),
                            None,
                        )
                    })?
                    .into(),
                ChatCompletionRequestUserMessageArgs::default()
                    .content(query.as_str())
                    .build()
                    .map_err(|e| {
                        rmcp::ErrorData::internal_error(
                            format!("Failed to build user message: {e}"),
                            None,
                        )
                    })?
                    .into(),
            ])
            .build()
            .map_err(|e| {
                rmcp::ErrorData::internal_error(format!("Failed to build request: {e}"), None)
            })?;

        let response = self.client.chat().create(request).await.map_err(|e| {
            rmcp::ErrorData::internal_error(format!("LLM request failed: {e}"), None)
        })?;

        let text = response
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .unwrap_or_else(|| "No response from LLM.".to_string());

        Ok(CallToolResult::success(vec![Content::text(text)]))
    }
}

#[tool_handler]
impl ServerHandler for OnlineSearchAgent {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("Online Search Agent", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Online Search Agent provides web search and research capabilities powered by an LLM with live internet access. \
                 It exposes a single tool `web_search` that accepts a natural language query and returns a structured markdown response \
                 with a summary, detailed findings, and numbered source URLs. \
                 Use it to gather up-to-date information, verify facts, research topics in depth, or collect references. \
                 The response is formatted for easy consumption by AI agents in multi-step workflows."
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

    let base_url =
        env::var("LLM_BASE_URL").unwrap_or_else(|_| "https://api.perplexity.ai".to_string());
    let api_key = env::var("LLM_API_KEY").expect("LLM_API_KEY environment variable must be set");
    let model = env::var("LLM_MODEL").unwrap_or_else(|_| "sonar-pro".to_string());

    tracing::info!(
        base_url = %base_url,
        model = %model,
        "Starting Online Search Agent MCP server"
    );

    let config = OpenAIConfig::new()
        .with_api_key(&api_key)
        .with_api_base(&base_url);
    let client = Client::with_config(config);

    let server = OnlineSearchAgent::new(client, model);
    let service = server.serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}

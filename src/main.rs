mod mcp;
mod tools;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tracing::{error, info, warn};

use mcp::protocol::{
    all_tools, Capabilities, InitializeResult, Request, Response, ServerInfo, ToolCallResult,
};
use tools::handlers::{
    handle_get_all_specs_markdown, handle_get_spec_markdown, handle_get_std_doc,
    handle_list_spec_files, handle_list_std_docs, handle_search_tests,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_env("SPEC_MCP_LOG")
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    info!("playwright-spec-mcp starting");
    run_server().await;
}

async fn run_server() {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let reader = BufReader::new(stdin);
    let mut lines = reader.lines();

    info!("MCP stdio server ready");

    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        let request: Request = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                let resp = Response::err(None, -32700, format!("Parse error: {}", e));
                send_response(&mut stdout, &resp).await;
                continue;
            }
        };

        if request.id.is_none() {
            continue;
        }

        let response = handle_request(request).await;
        send_response(&mut stdout, &response).await;
    }

    info!("stdin closed, shutting down");
}

async fn handle_request(req: Request) -> Response {
    let id = req.id.clone();

    match req.method.as_str() {
        "initialize" => {
            let result = InitializeResult {
                protocol_version: "2024-11-05".into(),
                capabilities: Capabilities { tools: json!({}) },
                server_info: ServerInfo {
                    name: "playwright-spec-mcp".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                },
            };
            Response::ok(id, serde_json::to_value(result).unwrap())
        }

        "tools/list" => Response::ok(id, json!({ "tools": all_tools() })),

        "tools/call" => {
            let params = req.params.unwrap_or(Value::Null);
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let tool_params =
                params.get("arguments").cloned().unwrap_or(Value::Object(Default::default()));

            let result = dispatch_tool(tool_name, &tool_params);
            Response::ok(id, serde_json::to_value(result).unwrap())
        }

        "ping" => Response::ok(id, json!({})),

        method => {
            warn!("Unknown method: {}", method);
            Response::err(id, -32601, format!("Method not found: {}", method))
        }
    }
}

fn dispatch_tool(name: &str, params: &Value) -> ToolCallResult {
    match name {
        "list_std_docs" => handle_list_std_docs(params),
        "get_std_doc" => handle_get_std_doc(params),
        "list_spec_files" => handle_list_spec_files(params),
        "get_spec_markdown" => handle_get_spec_markdown(params),
        "get_all_specs_markdown" => handle_get_all_specs_markdown(params),
        "search_tests" => handle_search_tests(params),
        unknown => ToolCallResult::error(format!("Unknown tool: {}", unknown)),
    }
}

async fn send_response(stdout: &mut tokio::io::Stdout, resp: &Response) {
    let mut line = serde_json::to_string(resp).unwrap_or_default();
    line.push('\n');
    if let Err(e) = stdout.write_all(line.as_bytes()).await {
        error!("Failed to write response: {}", e);
    }
    let _ = stdout.flush().await;
}

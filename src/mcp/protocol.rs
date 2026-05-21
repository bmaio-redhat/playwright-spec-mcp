use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
pub struct Request {
    #[allow(dead_code)]
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

#[derive(Debug, Serialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

impl Response {
    pub fn ok(id: Option<Value>, result: Value) -> Self {
        Self { jsonrpc: "2.0".into(), id, result: Some(result), error: None }
    }
    pub fn err(id: Option<Value>, code: i64, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: None,
            error: Some(RpcError { code, message: message.into() }),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct Capabilities {
    pub tools: Value,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub protocol_version: String,
    pub capabilities: Capabilities,
    pub server_info: ServerInfo,
}

#[derive(Debug, Serialize)]
pub struct ContentItem {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallResult {
    pub content: Vec<ContentItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

impl ToolCallResult {
    pub fn text(s: impl Into<String>) -> Self {
        Self { content: vec![ContentItem { kind: "text".into(), text: s.into() }], is_error: None }
    }
    pub fn error(s: impl Into<String>) -> Self {
        Self {
            content: vec![ContentItem { kind: "text".into(), text: s.into() }],
            is_error: Some(true),
        }
    }
}

pub fn all_tools() -> Value {
    json!([
        {
            "name": "list_std_docs",
            "description": "List all STD (Software Test Description) markdown documents. These are the primary human-readable test case definitions. Falls back to PLAYWRIGHT_DOCS_ROOT env var.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "docs_root": { "type": "string", "description": "Absolute path to the playwright docs directory. Defaults to PLAYWRIGHT_DOCS_ROOT env var." },
                    "filter": { "type": "string", "description": "Optional path substring filter (e.g. 'tier1', 'checkups')" }
                },
                "required": []
            }
        },
        {
            "name": "get_std_doc",
            "description": "Get a specific STD document by relative path (e.g. 'tier1/checkups.md'). Returns the full STD content with spec metadata (Jira IDs, tags, skip status) appended from the matching spec file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "doc": { "type": "string", "description": "Relative path to the STD doc, e.g. 'tier1/checkups.md'" },
                    "docs_root": { "type": "string", "description": "Absolute path to the playwright docs directory. Defaults to PLAYWRIGHT_DOCS_ROOT env var." },
                    "root": { "type": "string", "description": "Absolute path to the playwright tests directory for spec metadata. Defaults to PLAYWRIGHT_TESTS_ROOT env var." }
                },
                "required": ["doc"]
            }
        },
        {
            "name": "get_all_specs_markdown",
            "description": "Get all STD documents (or spec metadata if no docs root) for a tier/feature. Use this for a full overview. Falls back to PLAYWRIGHT_DOCS_ROOT and PLAYWRIGHT_TESTS_ROOT env vars.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Absolute path to playwright tests directory. Defaults to PLAYWRIGHT_TESTS_ROOT env var." },
                    "docs_root": { "type": "string", "description": "Absolute path to playwright docs directory. Defaults to PLAYWRIGHT_DOCS_ROOT env var." },
                    "tier": { "type": "string", "description": "Tier filter: 'gating', 'tier1', 'tier2', 'fleet-virtualization-acm', etc." },
                    "feature": { "type": "string", "description": "Feature filter (e.g. 'checkups', 'virtualmachines')" }
                },
                "required": []
            }
        },
        {
            "name": "list_spec_files",
            "description": "List all Playwright spec files organised by tier, annotated with whether a matching STD doc exists. Falls back to PLAYWRIGHT_TESTS_ROOT env var.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Absolute path to playwright tests directory. Defaults to PLAYWRIGHT_TESTS_ROOT env var." },
                    "docs_root": { "type": "string", "description": "Absolute path to playwright docs directory for STD coverage badges. Defaults to PLAYWRIGHT_DOCS_ROOT env var." }
                },
                "required": []
            }
        },
        {
            "name": "get_spec_markdown",
            "description": "Get the STD document for a specific spec file (if one exists), with spec metadata appended. Falls back to spec metadata only if no STD found.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Absolute path to the .spec.ts file" },
                    "docs_root": { "type": "string", "description": "Absolute path to playwright docs directory. Defaults to PLAYWRIGHT_DOCS_ROOT env var." }
                },
                "required": ["path"]
            }
        },
        {
            "name": "search_tests",
            "description": "Search test cases by Jira ID, name keyword, or tag across all spec files. Includes relevant STD excerpt in results when available.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Absolute path to playwright tests directory. Defaults to PLAYWRIGHT_TESTS_ROOT env var." },
                    "docs_root": { "type": "string", "description": "Absolute path to playwright docs directory. Defaults to PLAYWRIGHT_DOCS_ROOT env var." },
                    "query": { "type": "string", "description": "Search term: Jira ID (e.g. CNV-10789), keyword, or tag (e.g. @nonpriv)" }
                },
                "required": ["query"]
            }
        }
    ])
}

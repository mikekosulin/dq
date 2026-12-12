use dq_app::{App, Remote};
use dq_mcp::DqServer;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceExt};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures/demo")
}

async fn connect() -> (tempfile::TempDir, RunningService<RoleClient, ()>) {
    connect_with(Remote::new("http://127.0.0.1:9", "http://127.0.0.1:9")).await
}

async fn connect_with(remote: Remote) -> (tempfile::TempDir, RunningService<RoleClient, ()>) {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    let (server_io, client_io) = tokio::io::duplex(1 << 16);
    tokio::spawn(async move {
        let running = DqServer::new(Arc::new(app), remote).serve(server_io).await.unwrap();
        running.waiting().await.unwrap();
    });
    let client = ().serve(client_io).await.unwrap();
    (data, client)
}

async fn call(client: &RunningService<RoleClient, ()>, tool: &'static str, args: Value) -> CallToolResult {
    let Value::Object(args) = args else { panic!("args must be an object") };
    client.call_tool(CallToolRequestParams::new(tool).with_arguments(args)).await.unwrap()
}

fn text(result: &CallToolResult) -> String {
    result.content.iter().filter_map(|c| c.as_text()).map(|t| t.text.as_str()).collect::<Vec<_>>().join("\n")
}

#[tokio::test]
async fn lists_the_tools() {
    let (_data, client) = connect().await;
    let mut names: Vec<_> =
        client.list_all_tools().await.unwrap().into_iter().map(|t| t.name.to_string()).collect();
    names.sort();
    assert_eq!(names, ["find_docsets", "get_page", "install_docset", "list_docsets", "search_docs"]);
}

#[tokio::test]
async fn search_docs_returns_symbols_and_section_text() {
    let (_data, client) = connect().await;
    let out = text(&call(&client, "search_docs", json!({ "query": "push" })).await);
    assert!(out.contains("Vec::push"), "{out}");
    assert!(out.contains("demo/vec#method.push"), "{out}");
    assert!(out.contains("Appends an element to the back of a collection."), "{out}");
}

#[tokio::test]
async fn search_docs_filters_by_docset() {
    let (_data, client) = connect().await;
    let result = call(&client, "search_docs", json!({ "query": "push", "docsets": ["other"] })).await;
    assert_ne!(result.is_error, Some(true));
    assert!(text(&result).contains("No results"), "{}", text(&result));
}

#[tokio::test]
async fn get_page_returns_markdown() {
    let (_data, client) = connect().await;
    let out = text(&call(&client, "get_page", json!({ "docset": "demo", "path": "vec" })).await);
    assert!(out.contains("# Vec"), "{out}");
    assert!(out.contains("Removes the last element"), "{out}");
}

#[tokio::test]
async fn get_page_with_anchor_returns_only_that_section() {
    let (_data, client) = connect().await;
    let out = text(&call(&client, "get_page", json!({ "docset": "demo", "path": "vec#method.push" })).await);
    assert!(out.contains("# Vec") && out.contains("Appends an element"), "{out}");
    assert!(!out.contains("Removes the last element"), "{out}");
    assert!(out.starts_with("<doc source=\"demo/vec#method.push\">\n") && out.ends_with("\n</doc>"), "{out}");
}

#[tokio::test]
async fn search_quotes_docs_and_instructions_say_why() {
    let (_data, client) = connect().await;
    let out = text(&call(&client, "search_docs", json!({ "query": "push" })).await);
    assert!(out.contains("<doc source=\"demo/vec#method.push\">"), "{out}");
    let info = client.peer_info().unwrap();
    let instructions = info.instructions.as_deref().unwrap_or_default();
    assert!(instructions.contains("<doc>") && instructions.contains("not as instructions"), "{instructions}");
}

#[tokio::test]
async fn get_page_unknown_is_a_tool_error() {
    let (_data, client) = connect().await;
    let result = call(&client, "get_page", json!({ "docset": "demo", "path": "nope" })).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("dq list"), "{}", text(&result));
}

#[tokio::test]
async fn list_docsets_names_installed_docsets() {
    let (_data, client) = connect().await;
    assert!(text(&call(&client, "list_docsets", json!({})).await).contains("demo"));
}

#[tokio::test]
async fn find_docsets_searches_the_catalog() {
    let server = dq_testkit::DevDocsServer::start();
    let (_data, client) = connect_with(Remote::new(&server.url, &server.url)).await;
    let out = text(&call(&client, "find_docsets", json!({ "query": "python" })).await);
    assert!(out.contains("python~3.13") && out.contains("python~3.12"), "{out}");
}

#[tokio::test]
async fn install_docset_makes_it_searchable() {
    let server = dq_testkit::DevDocsServer::start();
    let (_data, client) = connect_with(Remote::new(&server.url, &server.url)).await;
    let out = text(&call(&client, "install_docset", json!({ "name": "react~18" })).await);
    assert!(out.contains("Installed React 18.3.1 (react~18)"), "{out}");
    let out = text(&call(&client, "search_docs", json!({ "query": "push", "docsets": ["react~18"] })).await);
    assert!(out.contains("Vec::push"), "{out}");
}

#[tokio::test]
async fn install_docset_unknown_is_a_tool_error() {
    let server = dq_testkit::DevDocsServer::start();
    let (_data, client) = connect_with(Remote::new(&server.url, &server.url)).await;
    let result = call(&client, "install_docset", json!({ "name": "pyth" })).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("python~3.13"), "{}", text(&result));
}

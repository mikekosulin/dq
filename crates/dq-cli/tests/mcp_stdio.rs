use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::transport::TokioChildProcess;
use std::path::PathBuf;
use std::process::Command;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures/demo")
}

#[tokio::test]
async fn dq_mcp_serves_tools_over_stdio() {
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let status = Command::new(dq)
        .env("DQ_DATA", data.path())
        .args(["import", "demo", fixture().to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());

    let mut cmd = tokio::process::Command::new(dq);
    cmd.env("DQ_DATA", data.path()).arg("mcp");
    let client = ().serve(TokioChildProcess::new(cmd).unwrap()).await.unwrap();

    let info = client.peer_info().unwrap();
    assert_eq!(info.server_info.as_ref().unwrap().name, "dq");

    let serde_json::Value::Object(args) = serde_json::json!({ "query": "push" }) else { unreachable!() };
    let result =
        client.call_tool(CallToolRequestParams::new("search_docs").with_arguments(args)).await.unwrap();
    let text: String = result.content.iter().filter_map(|c| c.as_text()).map(|t| t.text.clone()).collect();
    assert!(text.contains("Vec::push"), "{text}");
    client.cancel().await.unwrap();
}

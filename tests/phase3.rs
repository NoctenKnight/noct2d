use noct2d::mcp::McpServer;
use serde_json::{json, Value};

fn call(server: &mut McpServer, req: Value) -> Value {
    let raw = server
        .handle_line(&req.to_string())
        .expect("expected JSON-RPC response");
    serde_json::from_str(&raw).expect("valid JSON response")
}

#[test]
fn mcp_initialize_and_list_tools() {
    let mut server = McpServer::new();

    let init = call(
        &mut server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "noct2d");

    // Notification returns None
    let notif = server.handle_line(
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
    );
    assert!(notif.is_none());

    let list = call(
        &mut server,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    );
    let tools = list["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["eval", "inspect", "tx", "export"]);
}

#[test]
fn mcp_tx_rollback_and_atomic_eval() {
    let mut server = McpServer::new();

    // Base state
    call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "eval", "arguments": { "script": "base = circle(30) | fill(\"#111\")" } }
        }),
    );

    // Begin tx, add experimental shape, then rollback
    let tx_begin = call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "tx", "arguments": { "action": "begin" } }
        }),
    );
    assert!(tx_begin["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("\"depth\": 1"));

    call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "eval", "arguments": { "script": "temp = rect(10, 10)" } }
        }),
    );

    // Atomic eval failure must not mutate scene
    let err_eval = call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": { "name": "eval", "arguments": { "script": "good = circle(5)\nbad = unknown_prim(1)" } }
        }),
    );
    assert_eq!(err_eval["result"]["isError"], true);

    let tx_rb = call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": { "name": "tx", "arguments": { "action": "rollback" } }
        }),
    );
    assert!(tx_rb["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("\"shape_count\": 1"));

    // Inspect returns PNG image + lint report
    let inspect = call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 6, "method": "tools/call",
            "params": { "name": "inspect", "arguments": { "size": 256, "debug": true } }
        }),
    );
    let content = inspect["result"]["content"].as_array().unwrap();
    assert_eq!(content[0]["type"], "image");
    assert_eq!(content[0]["mimeType"], "image/png");
    assert!(!content[0]["data"].as_str().unwrap().is_empty());
    assert!(content[1]["text"].as_str().unwrap().contains("\"ok\": true"));

    // Export SVG
    let exp = call(
        &mut server,
        json!({
            "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": "export", "arguments": { "format": "svg" } }
        }),
    );
    let svg = exp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(svg.contains("<svg "));
    assert!(svg.contains("id=\"base\""));
    assert!(!svg.contains("id=\"temp\""));
}

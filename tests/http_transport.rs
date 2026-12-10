//! End-to-end test over Streamable HTTP (spec: `mcp-http-transport`): spawn
//! the compiled binary with `serve --http` on an ephemeral port, connect an
//! rmcp HTTP client, and verify the tool surface matches what stdio serves.

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use rmcp::ServiceExt;
use rmcp::model::{
    CallToolRequestParams, ContentBlock, GetPromptRequestParams, ReadResourceRequestParams,
    ResourceContents,
};
use rmcp::transport::streamable_http_client::StreamableHttpClientTransport;
use serde_json::{Value, json};

/// The `memory` tool schema as served over stdio (shared handler, schemars
/// output; identical over both transports).
const EXPECTED_SCHEMA: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "properties": {
    "command": {
      "description": "The ten memory commands, serialized as Anthropic's string enum.",
      "enum": ["view", "create", "str_replace", "insert", "delete", "rename", "describe", "history", "restore", "search"],
      "type": "string"
    },
    "description": {"description": "A short description of what the file is, recorded with the version the command writes.", "type": ["string", "null"]},
    "file_text": {"type": ["string", "null"]},
    "insert_line": {"format": "int64", "type": ["integer", "null"]},
    "insert_text": {"type": ["string", "null"]},
    "message": {"description": "A short note of what this change did, recorded with the version the command writes; required by `create`, `str_replace`, `insert`, and `restore`.", "type": ["string", "null"]},
    "new_path": {"type": ["string", "null"]},
    "new_str": {"type": ["string", "null"]},
    "old_str": {"type": ["string", "null"]},
    "path": {"type": "string"},
    "query": {"description": "The natural-language query for `search`.", "type": ["string", "null"]},
    "version": {"description": "A past version number, honored by `view` and required by `restore`.", "format": "int64", "type": ["integer", "null"]},
    "view_range": {
      "items": {"format": "int64", "type": "integer"},
      "maxItems": 2,
      "minItems": 2,
      "type": ["array", "null"]
    }
  },
  "required": ["command", "path"],
  "type": "object"
}"#;

fn temp_home(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "memorija-http-test-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn spawn_http_server(home: &Path, port: u16) -> Child {
    Command::new(env!("CARGO_BIN_EXE_memorija"))
        .args([
            "serve",
            "--http",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
        ])
        .env("HOME", home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn memorija serve --http")
}

/// Reserve an ephemeral port and release it for the server to bind.
fn ephemeral_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn wait_for_port(port: u16) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("http server never started listening on port {port}");
}

#[tokio::test]
async fn http_client_sees_stdio_identical_memory_tool() {
    let home = temp_home("e2e");
    let port = ephemeral_port();
    let mut server = spawn_http_server(&home, port);
    wait_for_port(port);

    let url = format!("http://127.0.0.1:{port}/mcp");
    let client =
        ().serve(StreamableHttpClientTransport::from_uri(url))
            .await
            .expect("client initialize over HTTP");

    // Tool listing: exactly `memory`, with the stdio-identical schema.
    let listed = client
        .list_tools(Default::default())
        .await
        .expect("list tools");
    assert_eq!(listed.tools.len(), 1, "exactly one tool over HTTP");
    let tool = &listed.tools[0];
    assert_eq!(tool.name, "memory");
    let schema = serde_json::to_value(&*tool.input_schema).unwrap();
    let expected: Value = serde_json::from_str(EXPECTED_SCHEMA).unwrap();
    assert_eq!(
        schema, expected,
        "schema must match the stdio-published one"
    );
    assert!(
        tool.description
            .as_deref()
            .unwrap_or("")
            .contains("Persistent memory files"),
        "description should be the shared `memory` tool description"
    );

    // A `view` call returns what stdio would for the same fresh-root state:
    // the root listing, which contains only the seeded MEMORY.md.
    let result = client
        .call_tool(
            CallToolRequestParams::new("memory").with_arguments(
                json!({"command": "view", "path": "/"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        )
        .await
        .expect("view call over HTTP");
    assert!(
        !result.is_error.unwrap_or(false),
        "view of a fresh root should succeed"
    );
    let text = result
        .content
        .iter()
        .filter_map(|block| match block {
            rmcp::model::ContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("MEMORY.md"),
        "root listing names the seed: {text}"
    );

    // First HTTP launch behaves like first stdio launch: root created + seeded.
    let seed = std::fs::read_to_string(home.join(".memorija/memories/MEMORY.md"))
        .expect("seed file written on first HTTP launch");
    assert!(seed.contains("persistent memory"));

    client.cancel().await.ok();
    server.kill().unwrap();
    server.wait().unwrap();
    let _ = std::fs::remove_dir_all(&home);
}

/// `memory` tool arguments from a JSON object.
fn memory_args(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().unwrap().clone()
}

/// Two concurrent writers on one file (spec: concurrent mutations are
/// serialized): the store stays parseable, one intact record per call, and the
/// file matches its latest record.
#[tokio::test]
async fn concurrent_writes_to_one_file_keep_the_store_valid() {
    let home = temp_home("concurrent");
    let port = ephemeral_port();
    let mut server = spawn_http_server(&home, port);
    wait_for_port(port);

    let url = format!("http://127.0.0.1:{port}/mcp");
    let client_a =
        ().serve(StreamableHttpClientTransport::from_uri(url.clone()))
            .await
            .expect("client A initialize over HTTP");
    let client_b =
        ().serve(StreamableHttpClientTransport::from_uri(url))
            .await
            .expect("client B initialize over HTTP");

    let created = client_a
        .call_tool(
            CallToolRequestParams::new("memory").with_arguments(memory_args(json!({
                "command": "create",
                "path": "/memories/race.txt",
                "file_text": "MARK\n",
                "message": "seed"
            }))),
        )
        .await
        .expect("create");
    assert!(!created.is_error.unwrap_or(false), "seed create failed");

    // Two connections, two calls in flight at once, both keeping MARK.
    let edit_a = client_a.call_tool(CallToolRequestParams::new("memory").with_arguments(
        memory_args(json!({
            "command": "str_replace",
            "path": "/memories/race.txt",
            "old_str": "MARK",
            "new_str": "a\nMARK",
            "message": "edit a"
        })),
    ));
    let edit_b = client_b.call_tool(CallToolRequestParams::new("memory").with_arguments(
        memory_args(json!({
            "command": "str_replace",
            "path": "/memories/race.txt",
            "old_str": "MARK",
            "new_str": "b\nMARK",
            "message": "edit b"
        })),
    ));
    let (edit_a, edit_b) = tokio::join!(edit_a, edit_b);
    let edit_a = edit_a.expect("call a");
    let edit_b = edit_b.expect("call b");
    assert!(!edit_a.is_error.unwrap_or(false), "edit a failed");
    assert!(!edit_b.is_error.unwrap_or(false), "edit b failed");

    let raw = std::fs::read_to_string(home.join(".memorija/versions/race.txt.jsonl"))
        .expect("store file exists");
    let records: Vec<Value> = raw
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is an intact record"))
        .collect();
    assert_eq!(records.len(), 3, "create + two edits");
    let seqs: Vec<u64> = records
        .iter()
        .map(|record| record["seq"].as_u64().unwrap())
        .collect();
    assert_eq!(seqs, vec![1, 2, 3], "contiguous per-path sequence");
    let latest = records.last().unwrap()["content"].as_str().unwrap();
    let on_disk = std::fs::read_to_string(home.join(".memorija/memories/race.txt")).unwrap();
    assert_eq!(on_disk, latest, "the file matches its latest record");

    client_a.cancel().await.ok();
    client_b.cancel().await.ok();
    server.kill().unwrap();
    server.wait().unwrap();
    let _ = std::fs::remove_dir_all(&home);
}

/// The text of a fetched prompt.
fn prompt_text(result: &rmcp::model::GetPromptResult) -> String {
    result
        .messages
        .iter()
        .filter_map(|message| match &message.content {
            ContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of a read resource.
fn resource_text(result: &rmcp::model::ReadResourceResult) -> String {
    result
        .contents
        .iter()
        .filter_map(|contents| match contents {
            ResourceContents::TextResourceContents { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `dream` prompt and the `memorija://dream` resource (spec:
/// `memory-dreaming`): the server advertises prompts and resources, the prompt
/// and the resource carry the same process, and a scope narrows the prompt.
#[tokio::test]
async fn dream_prompt_and_resource_over_http() {
    let home = temp_home("dream");
    let port = ephemeral_port();
    let mut server = spawn_http_server(&home, port);
    wait_for_port(port);

    let url = format!("http://127.0.0.1:{port}/mcp");
    let client =
        ().serve(StreamableHttpClientTransport::from_uri(url))
            .await
            .expect("client initialize over HTTP");

    // The server advertises tools, prompts, and resources.
    let info = client.peer_info().expect("server info after initialize");
    assert!(info.capabilities.tools.is_some(), "tools advertised");
    assert!(info.capabilities.prompts.is_some(), "prompts advertised");
    assert!(
        info.capabilities.resources.is_some(),
        "resources advertised"
    );

    // The `dream` prompt is listed with a description.
    let prompts = client.list_prompts(None).await.expect("list prompts");
    let dream = prompts
        .prompts
        .iter()
        .find(|prompt| prompt.name == "dream")
        .expect("the dream prompt is listed");
    assert!(
        dream
            .description
            .as_deref()
            .unwrap_or("")
            .contains("memory-consolidation procedure"),
        "{:?}",
        dream.description
    );

    // Fetching it without a scope returns the process, unscoped.
    let fetched = client
        .get_prompt(GetPromptRequestParams::new("dream"))
        .await
        .expect("get prompt");
    let fetched_text = prompt_text(&fetched);
    assert!(
        fetched_text.contains("consolidate the memory store"),
        "{fetched_text}"
    );
    assert!(
        !fetched_text.contains("Scope:"),
        "no scope line when none given"
    );

    // A scope narrows the run.
    let scoped = client
        .get_prompt(
            GetPromptRequestParams::new("dream")
                .with_arguments(memory_args(json!({ "scope": "projects/memorija" }))),
        )
        .await
        .expect("get scoped prompt");
    assert!(
        prompt_text(&scoped).contains("projects/memorija"),
        "the scope names the directory"
    );

    // The `memorija://dream` resource is listed and reads back the same process.
    let resources = client.list_resources(None).await.expect("list resources");
    let resource = resources
        .resources
        .iter()
        .find(|resource| resource.uri == "memorija://dream")
        .expect("the dream resource is listed");
    assert!(
        resource
            .description
            .as_deref()
            .unwrap_or("")
            .contains("memory-consolidation procedure"),
        "{:?}",
        resource.description
    );

    let read = client
        .read_resource(ReadResourceRequestParams::new("memorija://dream"))
        .await
        .expect("read resource");
    assert_eq!(
        resource_text(&read),
        fetched_text,
        "the prompt and the resource carry the same process"
    );

    client.cancel().await.ok();
    server.kill().unwrap();
    server.wait().unwrap();
    let _ = std::fs::remove_dir_all(&home);
}

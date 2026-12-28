//! The local tool against the hosted API's own code path.
//!
//! Every input here is a made-up moment (noon UTC on 1 January 2000 at 0°N
//! 0°E, read on 15 June 2026) and a made-up name. It is nobody's birth.

use noesis_core::EngineInput;
use noesis_orchestrator::WorkflowOrchestrator;
use selemene_local::{LocalEngines, DEFAULT_LEVEL};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn made_up_moment() -> Value {
    json!({
        "birth_data": {
            "name": "Example Person",
            "date": "2000-01-01",
            "time": "12:00",
            "latitude": 0.0,
            "longitude": 0.0,
            "timezone": "UTC"
        },
        "current_time": "2026-06-15T12:00:00Z"
    })
}

/// The engines the hosted API registers as native.
fn hosted_native_engines() -> WorkflowOrchestrator {
    let mut orchestrator = WorkflowOrchestrator::new();
    orchestrator.register_native_runtime_engines();
    orchestrator
}

/// Remove what legitimately differs between two runs of the same engine on
/// the same input: when and how long the run took, the financial biosensor's
/// `computed_at` stamp, and the order of Human Design's `defined_centers`,
/// which the engine emits in hash-map order.
fn comparable(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, _)| {
                    !matches!(
                        key.as_str(),
                        "calculation_time_ms" | "timestamp" | "computed_at"
                    )
                })
                .map(|(key, value)| {
                    let mut value = comparable(value);
                    if key == "defined_centers" {
                        if let Value::Array(items) = &mut value {
                            items.sort_by_key(|item| item.to_string());
                        }
                    }
                    (key.clone(), value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(comparable).collect()),
        other => other.clone(),
    }
}

#[test]
fn listing_names_every_engine_that_runs_locally_with_its_input_fields() {
    let listed = LocalEngines::new().list();

    // The hosted native set, minus the one engine there that needs a Python
    // service. A new native engine must be added here or left out on purpose.
    let mut expected = hosted_native_engines().list_engines();
    expected.retain(|id| id != "face-reading");
    expected.sort();
    let ids: Vec<&str> = listed.iter().map(|engine| engine.id.as_str()).collect();
    assert_eq!(ids, expected);

    for engine in &listed {
        let inputs = &engine.inputs;
        assert!(
            !(inputs.required.is_empty()
                && inputs.optional.is_empty()
                && inputs.options.is_empty()),
            "{} has no input fields described in src/inputs.rs",
            engine.id
        );
    }
}

#[tokio::test]
async fn calculation_equals_the_function_the_hosted_handler_calls() {
    let local = LocalEngines::new();
    let hosted = hosted_native_engines();
    let level = DEFAULT_LEVEL;

    for required in [
        "panchanga",
        "numerology",
        "human-design",
        "gene-keys",
        "vimshottari",
        "biorhythm",
    ] {
        assert!(local.ids().contains(&required), "{required} is missing");
    }

    for engine_id in local.ids() {
        let ours = local
            .calculate(engine_id, made_up_moment(), level)
            .await
            .unwrap_or_else(|error| panic!("{engine_id} failed locally: {error}"));
        let ours = serde_json::to_value(ours).unwrap();

        // What `calculate_handler` hands to `execute_engine` for this body:
        // the parsed input, the caller's identity, and the key's level.
        let mut input: EngineInput = serde_json::from_value(made_up_moment()).unwrap();
        input
            .options
            .insert("_auth".to_string(), json!({ "user_id": "local-test" }));
        input
            .options
            .insert("consciousness_level".to_string(), json!(level));
        let theirs = hosted
            .execute_engine(engine_id, input, level)
            .await
            .unwrap_or_else(|error| panic!("{engine_id} failed on the hosted path: {error}"));
        let theirs = serde_json::to_value(theirs).unwrap();

        for field in [
            "engine_id",
            "result",
            "witness_prompt",
            "consciousness_level",
            "metadata",
        ] {
            assert_eq!(
                comparable(&ours[field]),
                comparable(&theirs[field]),
                "{engine_id}: `{field}` differs from the hosted code path"
            );
        }

        // The envelope the hosted route wraps around that output.
        assert_eq!(ours["contract_version"], "v1", "{engine_id}");
        assert_eq!(ours["envelope_version"], "1", "{engine_id}");
        assert_eq!(
            ours["witness_prompts"],
            json!([{ "prompt": ours["witness_prompt"], "themes": [] }]),
            "{engine_id}"
        );
        assert_eq!(ours["provenance"]["runtime_kind"], "native", "{engine_id}");
        assert_eq!(
            ours["provenance"]["fallback_used"], ours["metadata"]["fallback_used"],
            "{engine_id}"
        );
        assert_eq!(
            ours["provenance"]["implementation_version"], ours["metadata"]["engine_version"],
            "{engine_id}"
        );
        assert_eq!(
            ours["processing_time_ms"], ours["metadata"]["calculation_time_ms"],
            "{engine_id}"
        );
        let stamp =
            |value: &Value| chrono::DateTime::parse_from_rfc3339(value.as_str().unwrap()).unwrap();
        assert_eq!(
            stamp(&ours["calculated_at"]),
            stamp(&ours["metadata"]["timestamp"]),
            "{engine_id}"
        );
    }
}

/// A line-delimited JSON-RPC conversation with `selemene mcp`, written by
/// hand so the test does not share a protocol library with the server.
struct McpClient {
    stdin: std::process::ChildStdin,
    lines: mpsc::Receiver<String>,
}

impl McpClient {
    fn notify(&mut self, method: &str) {
        writeln!(
            self.stdin,
            "{}",
            json!({ "jsonrpc": "2.0", "method": method })
        )
        .unwrap();
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(self.stdin, "{message}").unwrap();
        loop {
            let line = self
                .lines
                .recv_timeout(Duration::from_secs(60))
                .unwrap_or_else(|_| panic!("no answer to {method} within 60 seconds"));
            // Standard output must carry protocol messages and nothing else.
            let message: Value = serde_json::from_str(&line)
                .unwrap_or_else(|_| panic!("not a JSON-RPC message on standard output: {line}"));
            if message["id"] == json!(id) {
                assert!(message.get("error").is_none(), "{method} failed: {message}");
                return message["result"].clone();
            }
        }
    }
}

#[test]
fn mcp_round_trip_lists_the_tools_and_calculates_one() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_selemene"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start `selemene mcp`");
    let (sender, lines) = mpsc::channel();
    let stdout = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let mut client = McpClient {
        stdin: child.stdin.take().unwrap(),
        lines,
    };

    let hello = client.request(
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "selemene-local-test", "version": "0" }
        }),
    );
    assert_eq!(hello["serverInfo"]["name"], "selemene");
    assert!(hello["capabilities"]["tools"].is_object(), "{hello}");
    client.notify("notifications/initialized");

    let tools = client.request(2, "tools/list", json!({}));
    let mut names: Vec<&str> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["calculate", "list_engines"]);

    // Human Design goes through the Swiss Ephemeris, the part most likely to
    // write something of its own to standard output.
    let called = client.request(
        3,
        "tools/call",
        json!({
            "name": "calculate",
            "arguments": { "engine": "human-design", "input": made_up_moment() }
        }),
    );
    assert_ne!(called["isError"], json!(true), "{called}");
    let text = called["content"][0]["text"].as_str().expect("text content");
    let over_mcp: Value = serde_json::from_str(text).expect("the tool returns JSON");
    assert_eq!(over_mcp, called["structuredContent"]);

    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let in_process = runtime
        .block_on(LocalEngines::new().calculate("human-design", made_up_moment(), DEFAULT_LEVEL))
        .unwrap();
    // Through JSON text once, as the answer over MCP was: reading a decimal
    // back can move a float by its last bit, so both sides take the same trip.
    let in_process: Value =
        serde_json::from_str(&serde_json::to_string(&in_process).unwrap()).unwrap();
    assert_eq!(over_mcp["engine_id"], "human-design");
    assert_eq!(
        comparable(&over_mcp["result"]),
        comparable(&in_process["result"])
    );

    // Closing the client's end is how a host stops the server.
    drop(client);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait().unwrap() {
            Some(status) => {
                assert!(status.success(), "selemene mcp exited with {status}");
                break;
            }
            None if Instant::now() > deadline => {
                let _ = child.kill();
                panic!("selemene mcp did not exit after its input was closed");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

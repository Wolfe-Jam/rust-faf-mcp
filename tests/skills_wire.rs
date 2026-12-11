//! Skills extension (Beta) on the wire: the five lines of the 0.9.2 finish
//! line, asserted against the real binary over stdio, not the helpers.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SKILL_URI: &str = "skill://faf-context/SKILL.md";

/// One server session: initialize, then each request in turn, returning the
/// response to each (matched by id).
fn session(requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rust-faf-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start server");
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut send = |v: &Value| {
        stdin.write_all(v.to_string().as_bytes()).unwrap();
        stdin.write_all(b"\n").unwrap();
        stdin.flush().unwrap();
    };
    let mut read_id = |id: u64| -> Value {
        loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0, "server closed");
            let v: Value = serde_json::from_str(line.trim()).unwrap();
            if v["id"] == id {
                return v;
            }
        }
    };
    send(
        &json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
    );
    let init = read_id(0);
    send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    let mut out = vec![init];
    for (i, r) in requests.iter().enumerate() {
        let id = i as u64 + 1;
        let mut r = r.clone();
        r["jsonrpc"] = json!("2.0");
        r["id"] = json!(id);
        send(&r);
        out.push(read_id(id));
    }
    drop(stdin);
    child.wait().unwrap();
    out
}

#[test]
fn skills_extension_on_the_wire() {
    // Per-request _meta for protocol 2026-07-28, which the Skills Beta is
    // written for: rmcp sends resultType ("complete") on these requests.
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "t", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {}
    });
    let r = session(&[
        json!({"method":"skills/list","params":{"_meta": meta}}),
        json!({"method":"skills/get","params":{"_meta": meta, "uri": SKILL_URI}}),
        json!({"method":"skills/get","params":{"_meta": meta, "uri":"skill://nope/SKILL.md"}}),
        json!({"method":"resources/read","params":{"_meta": meta, "uri": SKILL_URI}}),
        json!({"method":"resources/read","params":{"_meta": meta, "uri":"skill://nope/SKILL.md"}}),
    ]);
    let (init, list, get, get_unknown, read, read_unknown) =
        (&r[0], &r[1], &r[2], &r[3], &r[4], &r[5]);

    // (1) the extension is declared
    assert!(
        init["result"]["capabilities"]["extensions"]["io.modelcontextprotocol/skills"].is_object(),
        "{init}"
    );

    // (2) skills/list: resultType, ttlMs, cacheScope; each resource has size + digest
    let lr = &list["result"];
    assert_eq!(lr["resultType"], "complete", "{list}");
    assert!(lr["ttlMs"].as_u64().is_some(), "{list}");
    assert!(lr["cacheScope"].is_string(), "{list}");
    let skill = &lr["skills"][0];
    assert_eq!(skill["uri"], SKILL_URI, "{list}");
    let res = &skill["resources"][0];
    let size = res["size"].as_u64().expect("size");
    let digest = res["digest"].as_str().expect("digest").to_string();

    // (3) skills/get returns the skill
    assert_eq!(get["result"]["skill"]["uri"], SKILL_URI, "{get}");

    // (4) an unknown skill URI is -32602
    assert_eq!(get_unknown["error"]["code"], -32602, "{get_unknown}");

    // (5) resources/read: bytes match the listed size and digest, text/markdown;
    //     an unknown skill:// URI is -32602
    let c = &read["result"]["contents"][0];
    assert_eq!(c["mimeType"], "text/markdown", "{read}");
    let text = c["text"].as_str().expect("text");
    assert_eq!(text.len() as u64, size);
    let hex: String = Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(format!("sha256:{hex}"), digest);
    assert_eq!(read_unknown["error"]["code"], -32602, "{read_unknown}");
}

#[test]
fn other_resources_unchanged() {
    // Non-skill resources keep their 0.9.1 behaviour.
    let r = session(&[
        json!({"method":"resources/read","params":{"uri":"faf://scoring/weights"}}),
        json!({"method":"resources/read","params":{"uri":"faf://nope"}}),
    ]);
    assert!(
        r[1]["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Mk4")
    );
    assert_eq!(r[2]["result"]["contents"][0]["text"], "Resource not found");
}

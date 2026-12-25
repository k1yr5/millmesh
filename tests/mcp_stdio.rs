use millmesh::Json;
use std::io::{Read, Write};
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_millmesh")
}

fn write_stdin(mut child: std::process::Child, input: Vec<u8>) -> std::process::Output {
    let mut stdin = child.stdin.take().unwrap();
    std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
        drop(stdin);
    });
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_end(&mut stdout)
        .unwrap();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_end(&mut stderr)
        .unwrap();
    let status = child.wait().unwrap();
    std::process::Output {
        status,
        stdout,
        stderr,
    }
}

fn spawn_mcp() -> std::process::Child {
    Command::new(bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn mcp_stdio_newline_framed_session() {
    let lines = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"integration-test","version":"0.1"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"model_dsl","arguments":{"source":"m = box(10, 10, 10).sub(box(4, 4, 20).translate(3, 3, -5)); export(m, \"part.stl\"); print(volume(m));"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"csg","arguments":{"operation":"difference","a":"box(10, 10, 10)","b":"box(4, 4, 20).translate(3, 3, -5)"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"export_stl","arguments":{"source":"box(10, 20, 30)"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mesh_info","arguments":{"source":"box(2, 3, 4)"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#.to_string(),
    ];
    let input = format!("{}\n", lines.join("\n")).into_bytes();
    let out = write_stdin(spawn_mcp(), input);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stderr.is_empty(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let responses: Vec<Json> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| Json::parse(l).unwrap())
        .collect();
    // 7 requests (the notification gets no response).
    assert_eq!(responses.len(), 7, "responses: {text}");
    let ids: Vec<f64> = responses
        .iter()
        .map(|r| r.get("id").unwrap().as_f64().unwrap())
        .collect();
    assert_eq!(ids, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);

    let init = responses[0].get("result").unwrap();
    assert_eq!(
        init.get("protocolVersion").unwrap().as_str(),
        Some("2025-06-18")
    );
    assert_eq!(
        init.get("serverInfo")
            .unwrap()
            .get("name")
            .unwrap()
            .as_str(),
        Some("millmesh")
    );
    assert!(init.get("capabilities").unwrap().get("tools").is_some());

    let tools = responses[1]
        .get("result")
        .unwrap()
        .get("tools")
        .unwrap()
        .as_array()
        .unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t.get("name").unwrap().as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["model_dsl", "export_stl", "mesh_info", "csg"]);

    // model_dsl: temp-dir run, exported file metrics, print output.
    let dsl = responses[2].get("result").unwrap();
    assert_eq!(dsl.get("isError").unwrap().as_bool(), Some(false));
    let sc = dsl.get("structuredContent").unwrap();
    let files = sc.get("files").unwrap().as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].get("name").unwrap().as_str(), Some("part.stl"));
    assert_eq!(files[0].get("format").unwrap().as_str(), Some("stl-binary"));
    assert_eq!(
        files[0]
            .get("metrics")
            .unwrap()
            .get("watertight")
            .unwrap()
            .as_bool(),
        Some(true)
    );
    let tris = files[0]
        .get("metrics")
        .unwrap()
        .get("triangles")
        .unwrap()
        .as_f64()
        .unwrap();
    assert_eq!(
        files[0].get("bytes").unwrap().as_f64().unwrap(),
        84.0 + 50.0 * tris
    );
    assert!(
        (sc.get("metrics")
            .unwrap()
            .get("volume")
            .unwrap()
            .as_f64()
            .unwrap()
            - 840.0)
            .abs()
            < 1e-6
    );
    assert_eq!(
        sc.get("prints").unwrap().as_array().unwrap()[0].as_str(),
        Some("840")
    );

    // csg tool.
    let csg = responses[3]
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    assert_eq!(csg.get("operation").unwrap().as_str(), Some("difference"));
    assert!(
        (csg.get("metrics")
            .unwrap()
            .get("volume")
            .unwrap()
            .as_f64()
            .unwrap()
            - 840.0)
            .abs()
            < 1e-6
    );
    assert_eq!(
        csg.get("metrics")
            .unwrap()
            .get("watertight")
            .unwrap()
            .as_bool(),
        Some(true)
    );

    // export_stl tool: base64 binary STL that imports cleanly.
    let stl = responses[4]
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    assert_eq!(stl.get("format").unwrap().as_str(), Some("binary"));
    assert_eq!(stl.get("bytes").unwrap().as_f64(), Some(684.0));
    let raw = millmesh::mcp::base64_decode(stl.get("data").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(raw.len(), 684);
    let mesh = millmesh::import_stl(&raw).unwrap();
    assert!(mesh.is_watertight());
    assert!((mesh.volume() - 6000.0).abs() < 1e-3);

    // mesh_info tool.
    let info = responses[5]
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    assert_eq!(info.get("format").unwrap().as_str(), Some("dsl"));
    assert_eq!(
        info.get("metrics").unwrap().get("volume").unwrap().as_f64(),
        Some(24.0)
    );
    assert_eq!(
        info.get("metrics")
            .unwrap()
            .get("watertight")
            .unwrap()
            .as_bool(),
        Some(true)
    );

    // ping.
    assert!(responses[6]
        .get("result")
        .unwrap()
        .as_object()
        .unwrap()
        .is_empty());
}

#[test]
fn mcp_mesh_info_requires_exactly_one_source_and_accepts_bom() {
    let mixed = Json::obj(vec![
        ("jsonrpc", Json::str("2.0")),
        ("id", Json::Num(1.0)),
        ("method", Json::str("tools/call")),
        (
            "params",
            Json::obj(vec![
                ("name", Json::str("mesh_info")),
                (
                    "arguments",
                    Json::obj(vec![
                        ("source", Json::str("box(2, 2, 2)")),
                        ("path", Json::str("ignored-file.stl")),
                    ]),
                ),
            ]),
        ),
    ]);
    let bom_dsl = Json::obj(vec![
        ("jsonrpc", Json::str("2.0")),
        ("id", Json::Num(2.0)),
        ("method", Json::str("tools/call")),
        (
            "params",
            Json::obj(vec![
                ("name", Json::str("model_dsl")),
                (
                    "arguments",
                    Json::obj(vec![(
                        "source",
                        Json::str("\u{feff}m = box(2, 3, 4); print(volume(m));"),
                    )]),
                ),
            ]),
        ),
    ]);
    let input = format!("{mixed}\n{bom_dsl}\n").into_bytes();
    let out = write_stdin(spawn_mcp(), input);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    let responses: Vec<Json> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| Json::parse(l).unwrap())
        .collect();
    assert_eq!(responses.len(), 2);

    let first = responses[0].get("result").unwrap();
    assert_eq!(first.get("isError").unwrap().as_bool(), Some(true));
    let msg = first.get("content").unwrap().as_array().unwrap()[0]
        .get("text")
        .unwrap()
        .as_str()
        .unwrap();
    assert!(msg.contains("provide one of"), "msg: {msg}");
    assert!(msg.contains("exactly one is required"), "msg: {msg}");
    assert!(msg.contains("source, path"), "msg: {msg}");

    let second = responses[1].get("result").unwrap();
    assert_eq!(second.get("isError").unwrap().as_bool(), Some(false));
    let sc = second.get("structuredContent").unwrap();
    assert_eq!(
        sc.get("prints").unwrap().as_array().unwrap()[0].as_str(),
        Some("24")
    );
    assert_eq!(
        sc.get("metrics").unwrap().get("volume").unwrap().as_f64(),
        Some(24.0)
    );
}

#[test]
fn mcp_stdio_content_length_framing() {
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#;
    let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let input = format!(
        "Content-Length: {}\r\nContent-Type: application/json\r\n\r\n{}{}\n",
        init.len(),
        init,
        ping
    )
    .into_bytes();
    let out = write_stdin(spawn_mcp(), input);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("Content-Length: "), "output: {text}");
    let (headers, rest) = text.split_once("\r\n\r\n").unwrap();
    let len: usize = headers["Content-Length: ".len()..].parse().unwrap();
    let (body, rest) = rest.split_at(len);
    let init_resp = Json::parse(body).unwrap();
    assert_eq!(init_resp.get("id").unwrap().as_f64(), Some(1.0));
    assert_eq!(
        init_resp
            .get("result")
            .unwrap()
            .get("protocolVersion")
            .unwrap()
            .as_str(),
        Some("2024-11-05")
    );
    let ping_resp = Json::parse(rest.trim()).unwrap();
    assert_eq!(ping_resp.get("id").unwrap().as_f64(), Some(2.0));
    assert!(ping_resp.get("result").is_some());
}

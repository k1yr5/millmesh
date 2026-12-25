//! Stdio Model Context Protocol (MCP) server.
//!
//! Transport: newline-delimited JSON-RPC 2.0 (the MCP stdio standard). For
//! compatibility with LSP-style clients the server also accepts
//! `Content-Length` framed messages and answers in the framing it received.
//!
//! Tools: `model_dsl`, `export_stl`, `mesh_info`, `csg`.

use crate::csg;
use crate::dsl::{ExportRecord, Runner};
use crate::io::{export_stl_ascii, export_stl_binary, import_stl_with_format};
use crate::json::Json;
use crate::mesh::Mesh;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SERVER_NAME: &str = "millmesh";
pub const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
/// Refuse absurd Content-Length frames (64 MiB is far above any modeling call).
const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;

// ---------------------------------------------------------------------------
// Stdio transport
// ---------------------------------------------------------------------------

/// Serve MCP requests from `reader` until EOF, writing responses to `writer`.
pub fn serve<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> io::Result<()> {
    loop {
        let mut first = String::new();
        let n = reader.read_line(&mut first)?;
        if n == 0 {
            break;
        }
        let first_trim = first.trim_end_matches(['\r', '\n']);
        if first_trim.trim().is_empty() {
            continue;
        }
        let lower = first_trim.to_ascii_lowercase();
        if lower.starts_with("content-length:") {
            let Some((_, value)) = first_trim.split_once(':') else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "malformed Content-Length header",
                ));
            };
            let len: usize = value.trim().parse().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid Content-Length value")
            })?;
            if len > MAX_FRAME_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Content-Length frame too large",
                ));
            }
            // Consume the remaining headers up to the blank line.
            loop {
                let mut header = String::new();
                let m = reader.read_line(&mut header)?;
                if m == 0 || header.trim_end_matches(['\r', '\n']).is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf)?;
            let payload = String::from_utf8_lossy(&buf);
            respond(&payload, true, &mut writer)?;
        } else {
            respond(first_trim, false, &mut writer)?;
        }
    }
    Ok(())
}

fn respond<W: Write>(payload: &str, framed: bool, writer: &mut W) -> io::Result<()> {
    let response = match Json::parse(payload) {
        Ok(msg) => handle_message(&msg),
        Err(e) => Some(error_response(
            Json::Null,
            -32700,
            &format!("Parse error: {e}"),
        )),
    };
    if let Some(resp) = response {
        let text = resp.to_string();
        if framed {
            write!(writer, "Content-Length: {}\r\n\r\n{}", text.len(), text)?;
        } else {
            writeln!(writer, "{}", text)?;
        }
        writer.flush()?;
    }
    Ok(())
}

fn success_response(id: Json, result: Json) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::str("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn error_response(id: Json, code: i64, message: &str) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::str("2.0")),
        ("id", id),
        (
            "error",
            Json::obj(vec![
                ("code", Json::Num(code as f64)),
                ("message", Json::str(message)),
            ]),
        ),
    ])
}

// ---------------------------------------------------------------------------
// JSON-RPC / MCP dispatch
// ---------------------------------------------------------------------------

/// Handle one decoded JSON-RPC message. Returns `None` for notifications.
pub fn handle_message(msg: &Json) -> Option<Json> {
    if !matches!(msg, Json::Obj(_)) {
        return Some(error_response(Json::Null, -32600, "Invalid Request"));
    }
    let id = msg.get("id").cloned();
    let Some(method) = msg.get("method").and_then(Json::as_str) else {
        return Some(error_response(
            id.unwrap_or(Json::Null),
            -32600,
            "Invalid Request: missing method",
        ));
    };
    // JSON-RPC notifications carry no id and never receive a response.
    let id = id?;
    let params = msg.get("params").cloned().unwrap_or(Json::Null);
    let outcome: Result<Json, (i64, String)> = match method {
        "initialize" => Ok(handle_initialize(&params)),
        "ping" => Ok(Json::obj(vec![])),
        "tools/list" => Ok(tools_list()),
        "tools/call" => handle_tools_call(&params),
        "notifications/initialized" | "initialized" => Ok(Json::Null),
        other => Err((-32601, format!("Method not found: {other}"))),
    };
    Some(match outcome {
        Ok(result) => success_response(id, result),
        Err((code, message)) => error_response(id, code, &message),
    })
}

fn handle_initialize(params: &Json) -> Json {
    let requested = params
        .get("protocolVersion")
        .and_then(Json::as_str)
        .unwrap_or("");
    let version = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
        requested
    } else {
        SUPPORTED_PROTOCOL_VERSIONS[0]
    };
    Json::obj(vec![
        ("protocolVersion", Json::str(version)),
        (
            "capabilities",
            Json::obj(vec![(
                "tools",
                Json::obj(vec![("listChanged", Json::Bool(false))]),
            )]),
        ),
        (
            "serverInfo",
            Json::obj(vec![
                ("name", Json::str(SERVER_NAME)),
                ("version", Json::str(env!("CARGO_PKG_VERSION"))),
            ]),
        ),
        (
            "instructions",
            Json::str(
                "Headless parametric 3D modeling engine. Units are millimetres (by convention), Z is up. box/cylinder/cone/wedge/extrude start at the origin and grow into +X/+Y/+Z; sphere and torus are centred on the origin. Use model_dsl to script models and export files, export_stl to get STL bytes, mesh_info to measure a mesh, and csg for boolean operations.",
            ),
        ),
    ])
}

fn tools_list() -> Json {
    let model_dsl = Json::obj(vec![
        ("name", Json::str("model_dsl")),
        (
            "description",
            Json::str(
                "Run millmesh DSL (parametric 3D modeling language) in an isolated temporary directory. Use export(mesh, \"name.stl\") for binary STL, export_ascii(...) for ASCII STL, or a .obj path for Wavefront OBJ. Returns printed output, the exported file list with byte sizes and mesh metrics, and top-level metrics for the last exported mesh (or the final mesh expression).",
            ),
        ),
        (
            "inputSchema",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![(
                        "source",
                        Json::obj(vec![
                            ("type", Json::str("string")),
                            (
                                "description",
                                Json::str(
                                    "millmesh DSL program, e.g. m = box(20,20,4).sub(cylinder(3,10).translate(10,10,0)); export(m, \"plate.stl\"); print(volume(m));",
                                ),
                            ),
                        ]),
                    )]),
                ),
                ("required", Json::arr(vec![Json::str("source")])),
            ]),
        ),
    ]);

    let export_stl = Json::obj(vec![
        ("name", Json::str("export_stl")),
        (
            "description",
            Json::str(
                "Evaluate millmesh DSL and return an STL file. The mesh is the last mesh-valued expression (or the mesh passed to export). `format` is 'binary' (default) or 'ascii'. If `save_path` is given the file is also written there. The result JSON has `bytes`, `metrics`, `encoding` and `data`: base64 for binary STL, raw STL text for ASCII.",
            ),
        ),
        (
            "inputSchema",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![
                        (
                            "source",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                (
                                    "description",
                                    Json::str("DSL program ending in (or exporting) a mesh, e.g. box(20,20,5).sub(cylinder(4,20))"),
                                ),
                            ]),
                        ),
                        (
                            "format",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("enum", Json::arr(vec![Json::str("binary"), Json::str("ascii")])),
                                ("default", Json::str("binary")),
                            ]),
                        ),
                        (
                            "save_path",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                (
                                    "description",
                                    Json::str("Optional file path on the server machine. Relative paths resolve against the server's working directory."),
                                ),
                            ]),
                        ),
                    ]),
                ),
                ("required", Json::arr(vec![Json::str("source")])),
            ]),
        ),
    ]);

    let mesh_info = Json::obj(vec![
        ("name", Json::str("mesh_info")),
        (
            "description",
            Json::str(
                "Measure a mesh from exactly one of: `source` (millmesh DSL program/expression), `stl_base64` (binary or ASCII STL encoded as base64), or `path` (path to an STL file on the server). Returns volume, surface_area, bounding box, triangle/vertex counts and watertightness.",
            ),
        ),
        (
            "inputSchema",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![
                        (
                            "source",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("description", Json::str("DSL program or expression producing a mesh.")),
                            ]),
                        ),
                        (
                            "stl_base64",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("description", Json::str("Base64-encoded binary or ASCII STL data.")),
                            ]),
                        ),
                        (
                            "path",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("description", Json::str("Path to an STL file readable by the server.")),
                            ]),
                        ),
                    ]),
                ),
                (
                    "anyOf",
                    Json::arr(vec![
                        Json::obj(vec![("required", Json::arr(vec![Json::str("source")]))]),
                        Json::obj(vec![("required", Json::arr(vec![Json::str("stl_base64")]))]),
                        Json::obj(vec![("required", Json::arr(vec![Json::str("path")]))]),
                    ]),
                ),
            ]),
        ),
    ]);

    let csg_tool = Json::obj(vec![
        ("name", Json::str("csg")),
        (
            "description",
            Json::str(
                "Boolean CSG operation between two solid meshes. `a` and `b` are millmesh DSL expressions that each evaluate to a mesh, e.g. \"box(40,30,4)\" and \"cylinder(3,12).translate(10,10,0)\". operation is union, difference (a minus b) or intersection. Returns the resulting mesh metrics.",
            ),
        ),
        (
            "inputSchema",
            Json::obj(vec![
                ("type", Json::str("object")),
                (
                    "properties",
                    Json::obj(vec![
                        (
                            "operation",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                (
                                    "enum",
                                    Json::arr(vec![
                                        Json::str("union"),
                                        Json::str("difference"),
                                        Json::str("intersection"),
                                    ]),
                                ),
                            ]),
                        ),
                        (
                            "a",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("description", Json::str("DSL expression for the first (left) solid.")),
                            ]),
                        ),
                        (
                            "b",
                            Json::obj(vec![
                                ("type", Json::str("string")),
                                ("description", Json::str("DSL expression for the second (right) solid.")),
                            ]),
                        ),
                    ]),
                ),
                (
                    "required",
                    Json::arr(vec![Json::str("operation"), Json::str("a"), Json::str("b")]),
                ),
            ]),
        ),
    ]);

    Json::obj(vec![(
        "tools",
        Json::arr(vec![model_dsl, export_stl, mesh_info, csg_tool]),
    )])
}

fn tool_ok(value: Json) -> Json {
    let text = value.pretty();
    Json::obj(vec![
        (
            "content",
            Json::arr(vec![Json::obj(vec![
                ("type", Json::str("text")),
                ("text", Json::Str(text)),
            ])]),
        ),
        ("structuredContent", value),
        ("isError", Json::Bool(false)),
    ])
}

fn tool_error(message: &str) -> Json {
    Json::obj(vec![
        (
            "content",
            Json::arr(vec![Json::obj(vec![
                ("type", Json::str("text")),
                ("text", Json::Str(format!("Error: {message}"))),
            ])]),
        ),
        ("isError", Json::Bool(true)),
    ])
}

fn handle_tools_call(params: &Json) -> Result<Json, (i64, String)> {
    let Some(name) = params.get("name").and_then(Json::as_str) else {
        return Err((
            -32602,
            "Invalid params: tools/call requires a string 'name'".into(),
        ));
    };
    let empty = Json::obj(vec![]);
    let args = match params.get("arguments") {
        None | Some(Json::Null) => &empty,
        Some(v) if v.as_object().is_some() => v,
        Some(_) => {
            return Err((
                -32602,
                "Invalid params: 'arguments' must be an object".into(),
            ));
        }
    };
    let result = match name {
        "model_dsl" => tool_model_dsl(args),
        "export_stl" => tool_export_stl(args),
        "mesh_info" => tool_mesh_info(args),
        "csg" => tool_csg(args),
        other => {
            return Err((-32602, format!("Invalid params: unknown tool '{other}'")));
        }
    };
    Ok(match result {
        Ok(value) => tool_ok(value),
        Err(message) => tool_error(&message),
    })
}

// ---------------------------------------------------------------------------
// Temporary directories and argument helpers
// ---------------------------------------------------------------------------

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// RAII temporary directory used for MCP DSL runs; removed on drop.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tool: &str) -> Result<Self, String> {
        let base = std::env::temp_dir();
        for _ in 0..128 {
            let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = base.join(format!(
                "millmesh-mcp-{}-{}-{}",
                std::process::id(),
                counter,
                nanos
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(TempDir { path }),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("{tool}: cannot create temp directory: {e}")),
            }
        }
        Err(format!("{tool}: cannot allocate a temp directory"))
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn require_str<'a>(args: &'a Json, key: &str, tool: &str) -> Result<&'a str, String> {
    match args.get(key) {
        Some(Json::Str(s)) => Ok(s.as_str()),
        Some(other) => Err(format!(
            "{tool}: '{key}' must be a string, got {}",
            json_type_name(other)
        )),
        None => Err(format!("{tool}: missing required argument '{key}'")),
    }
}

fn optional_str<'a>(args: &'a Json, key: &str, tool: &str) -> Result<Option<&'a str>, String> {
    match args.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Str(s)) => Ok(Some(s.as_str())),
        Some(other) => Err(format!(
            "{tool}: '{key}' must be a string, got {}",
            json_type_name(other)
        )),
    }
}

fn json_type_name(v: &Json) -> &'static str {
    match v {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Num(_) => "number",
        Json::Str(_) => "string",
        Json::Arr(_) => "array",
        Json::Obj(_) => "object",
    }
}

/// Evaluate DSL source in `dir` and return its final mesh along with the run.
fn eval_mesh_source(
    source: &str,
    dir: &Path,
    tool: &str,
) -> Result<(Mesh, crate::dsl::RunResult), String> {
    let mut runner = Runner::new(dir, dir);
    let run = runner
        .run(source)
        .map_err(|e| format!("{tool}: DSL error: {e}"))?;
    let Some(mesh) = run.last_mesh.clone() else {
        return Err(format!(
            "{tool}: DSL source did not produce a mesh; end with a mesh expression such as box(10,10,10)"
        ));
    };
    Ok((mesh, run))
}

fn prints_json(prints: &[String]) -> Json {
    Json::arr(prints.iter().map(|s| Json::str(s.clone())).collect())
}

// ---------------------------------------------------------------------------
// Tools
// ---------------------------------------------------------------------------

fn tool_model_dsl(args: &Json) -> Result<Json, String> {
    let source = require_str(args, "source", "model_dsl")?;
    let tmp = TempDir::new("model_dsl")?;
    let mut runner = Runner::new(tmp.path(), tmp.path());
    let run = runner
        .run(source)
        .map_err(|e| format!("model_dsl: DSL error: {e}"))?;
    // Confirm exported files really landed in the temp dir and report their sizes.
    let mut files = Vec::with_capacity(run.exports.len());
    for rec in &run.exports {
        let path = tmp.path().join(&rec.name);
        let meta = fs::metadata(&path)
            .map_err(|e| format!("model_dsl: exported file '{}' is missing: {e}", rec.name))?;
        if meta.len() as usize != rec.bytes {
            return Err(format!(
                "model_dsl: exported file '{}' has {} bytes on disk, expected {}",
                rec.name,
                meta.len(),
                rec.bytes
            ));
        }
        files.push(export_record_json(rec));
    }
    let metrics = run
        .exports
        .last()
        .map(|e| e.metrics.to_json())
        .or_else(|| run.last_mesh.as_ref().map(|m| m.metrics().to_json()))
        .unwrap_or(Json::Null);
    Ok(Json::obj(vec![
        ("prints", prints_json(&run.prints)),
        ("files", Json::Arr(files)),
        ("metrics", metrics),
        ("value", Json::str(run.value.display_string())),
    ]))
}

fn export_record_json(rec: &ExportRecord) -> Json {
    rec.to_json()
}

fn tool_export_stl(args: &Json) -> Result<Json, String> {
    let source = require_str(args, "source", "export_stl")?;
    let format_raw = optional_str(args, "format", "export_stl")?.unwrap_or("binary");
    let ascii = match format_raw.trim().to_ascii_lowercase().as_str() {
        "binary" | "stl" | "stl-binary" | "stl_binary" | "bin" => false,
        "ascii" | "stl-ascii" | "stl_ascii" | "ascii-stl" | "stla" | "text" => true,
        other => {
            return Err(format!(
                "export_stl: unknown format '{other}' (use \"binary\" or \"ascii\")"
            ));
        }
    };
    let save_path = optional_str(args, "save_path", "export_stl")?;
    let tmp = TempDir::new("export_stl")?;
    let (mesh, run) = eval_mesh_source(source, tmp.path(), "export_stl")?;
    let (bytes, data, format_name, encoding) = if ascii {
        let text = export_stl_ascii(&mesh);
        (text.clone().into_bytes(), text, "ascii", "utf8")
    } else {
        let bytes = export_stl_binary(&mesh);
        let data = base64_encode(&bytes);
        (bytes, data, "binary", "base64")
    };
    let mut pairs: Vec<(&str, Json)> = vec![
        ("format", Json::str(format_name)),
        ("bytes", Json::Num(bytes.len() as f64)),
        ("encoding", Json::str(encoding)),
        ("metrics", mesh.metrics().to_json()),
        ("data", Json::Str(data)),
    ];
    if let Some(sp) = save_path {
        if sp.trim().is_empty() {
            return Err("export_stl: 'save_path' must not be empty".into());
        }
        let target = PathBuf::from(sp);
        let target = if target.is_absolute() {
            target
        } else {
            std::env::current_dir()
                .map_err(|e| format!("export_stl: cannot resolve current directory: {e}"))?
                .join(target)
        };
        if let Some(parent) = target.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    format!(
                        "export_stl: cannot create directory {}: {e}",
                        parent.display()
                    )
                })?;
            }
        }
        fs::write(&target, &bytes)
            .map_err(|e| format!("export_stl: cannot write {}: {e}", target.display()))?;
        pairs.push(("saved_to", Json::Str(target.to_string_lossy().into_owned())));
    }
    if !run.prints.is_empty() {
        pairs.push(("prints", prints_json(&run.prints)));
    }
    Ok(Json::obj(pairs))
}

fn tool_mesh_info(args: &Json) -> Result<Json, String> {
    // The tool contract is "exactly one of source, stl_base64, path". Null is
    // treated as absent; any other value (even a wrongly typed one) counts as
    // a supplied source so mixed calls fail loudly instead of silently picking
    // the first key.
    let keys = ["source", "stl_base64", "path"];
    let provided: Vec<&str> = keys
        .iter()
        .copied()
        .filter(|k| matches!(args.get(k), Some(v) if !v.is_null()))
        .collect();
    if provided.len() != 1 {
        let got = if provided.is_empty() {
            "none".to_string()
        } else {
            provided.join(", ")
        };
        return Err(format!(
            "mesh_info: provide one of 'source', 'stl_base64' or 'path'; exactly one is required (got {got})"
        ));
    }
    match provided[0] {
        "source" => {
            let Some(source) = optional_str(args, "source", "mesh_info")? else {
                return Err("mesh_info: 'source' must be a string".into());
            };
            let tmp = TempDir::new("mesh_info")?;
            let (mesh, _) = eval_mesh_source(source, tmp.path(), "mesh_info")?;
            Ok(Json::obj(vec![
                ("format", Json::str("dsl")),
                ("metrics", mesh.metrics().to_json()),
            ]))
        }
        "stl_base64" => {
            let Some(b64) = optional_str(args, "stl_base64", "mesh_info")? else {
                return Err("mesh_info: 'stl_base64' must be a string".into());
            };
            let bytes =
                base64_decode(b64).map_err(|e| format!("mesh_info: invalid stl_base64: {e}"))?;
            let (mesh, fmt) =
                import_stl_with_format(&bytes).map_err(|e| format!("mesh_info: {e}"))?;
            Ok(Json::obj(vec![
                ("format", Json::str(fmt.name())),
                ("bytes", Json::Num(bytes.len() as f64)),
                ("metrics", mesh.metrics().to_json()),
            ]))
        }
        _ => {
            let Some(path) = optional_str(args, "path", "mesh_info")? else {
                return Err("mesh_info: 'path' must be a string".into());
            };
            let data =
                fs::read(path).map_err(|e| format!("mesh_info: cannot read '{path}': {e}"))?;
            let (mesh, fmt) =
                import_stl_with_format(&data).map_err(|e| format!("mesh_info: {e}"))?;
            Ok(Json::obj(vec![
                ("format", Json::str(fmt.name())),
                ("path", Json::str(path)),
                ("bytes", Json::Num(data.len() as f64)),
                ("metrics", mesh.metrics().to_json()),
            ]))
        }
    }
}

fn tool_csg(args: &Json) -> Result<Json, String> {
    let op_raw = require_str(args, "operation", "csg")?;
    let op = match op_raw.trim().to_ascii_lowercase().as_str() {
        "union" | "add" => "union",
        "difference" | "subtract" | "sub" => "difference",
        "intersection" | "intersect" => "intersection",
        other => {
            return Err(format!(
                "csg: unknown operation '{other}' (use union, difference or intersection)"
            ));
        }
    };
    let a_src = require_str(args, "a", "csg")?;
    let b_src = require_str(args, "b", "csg")?;
    let tmp = TempDir::new("csg")?;
    let (a, _) = eval_mesh_source(a_src, tmp.path(), "csg (a)")?;
    let (b, _) = eval_mesh_source(b_src, tmp.path(), "csg (b)")?;
    let result = match op {
        "union" => csg::union(&a, &b),
        "difference" => csg::difference(&a, &b),
        _ => csg::intersection(&a, &b),
    };
    let mesh = result.map_err(|e| format!("csg: {e}"))?;
    Ok(Json::obj(vec![
        ("operation", Json::str(op)),
        ("metrics", mesh.metrics().to_json()),
    ]))
}

// ---------------------------------------------------------------------------
// Base64 (for binary STL transfer inside JSON)
// ---------------------------------------------------------------------------

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0];
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);
        out.push(B64_ALPHABET[(b0 >> 2) as usize] as char);
        out.push(B64_ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHABET[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHABET[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("base64 length must be a multiple of 4".into());
    }
    let total_chunks = clean.len() / 4;
    let mut out = Vec::with_capacity(total_chunks * 3);
    for (ci, chunk) in clean.chunks(4).enumerate() {
        let last = ci + 1 == total_chunks;
        let mut vals = [0u8; 4];
        let mut pad = 0usize;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                if i < 2 {
                    return Err("invalid base64 padding".into());
                }
                if pad > 0 && chunk[i - 1] != b'=' {
                    return Err("invalid base64 padding".into());
                }
                pad += 1;
                vals[i] = 0;
            } else {
                if pad > 0 {
                    return Err("base64 padding characters must be at the end".into());
                }
                vals[i] = match c {
                    b'A'..=b'Z' => c - b'A',
                    b'a'..=b'z' => c - b'a' + 26,
                    b'0'..=b'9' => c - b'0' + 52,
                    b'+' | b'-' => 62,
                    b'/' | b'_' => 63,
                    _ => return Err(format!("invalid base64 character '{}'", c as char)),
                };
            }
        }
        if pad > 2 {
            return Err("invalid base64 padding".into());
        }
        if pad > 0 && !last {
            return Err("base64 padding is only allowed in the final quartet".into());
        }
        out.push((vals[0] << 2) | (vals[1] >> 4));
        if pad < 2 {
            out.push((vals[1] << 4) | (vals[2] >> 2));
        }
        if pad < 1 {
            out.push((vals[2] << 6) | vals[3]);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::export_stl_binary;
    use crate::json::Json;
    use crate::primitives::make_box;
    use std::io::Cursor;

    fn call_tool(name: &str, arguments: Json) -> Option<Json> {
        let req = Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("id", Json::Num(1.0)),
            ("method", Json::str("tools/call")),
            (
                "params",
                Json::obj(vec![("name", Json::str(name)), ("arguments", arguments)]),
            ),
        ]);
        handle_message(&req)
    }

    #[test]
    fn base64_roundtrip_and_errors() {
        for data in [
            &b""[..],
            &b"f"[..],
            &b"fo"[..],
            &b"foo"[..],
            &b"foobar"[..],
            &[0u8, 255, 128, 1, 2, 3, 250][..],
        ] {
            let enc = base64_encode(data);
            assert_eq!(enc.len() % 4, 0);
            assert_eq!(base64_decode(&enc).unwrap(), data);
        }
        assert_eq!(base64_encode(b"hello"), "aGVsbG8=");
        assert_eq!(base64_decode("aGVs bG8=\n").unwrap(), b"hello");
        assert!(base64_decode("aGVsbG8")
            .unwrap_err()
            .contains("multiple of 4"));
        for bad in ["====", "A===", "AA=A", "!!!!", "AAAA====", "AB=C"] {
            assert!(base64_decode(bad).is_err(), "expected error for {bad}");
        }
    }

    #[test]
    fn initialize_and_tools_list() {
        let req = Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("id", Json::Num(1.0)),
            ("method", Json::str("initialize")),
            (
                "params",
                Json::obj(vec![
                    ("protocolVersion", Json::str("2025-03-26")),
                    ("capabilities", Json::obj(vec![])),
                    ("clientInfo", Json::obj(vec![("name", Json::str("test"))])),
                ]),
            ),
        ]);
        let resp = handle_message(&req).unwrap();
        assert_eq!(resp.get("jsonrpc").unwrap().as_str(), Some("2.0"));
        let result = resp.get("result").unwrap();
        assert_eq!(
            result.get("protocolVersion").unwrap().as_str(),
            Some("2025-03-26")
        );
        assert_eq!(
            result
                .get("serverInfo")
                .unwrap()
                .get("name")
                .unwrap()
                .as_str(),
            Some("millmesh")
        );
        assert!(result.get("capabilities").unwrap().get("tools").is_some());

        let list = Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("id", Json::Str("abc".into())),
            ("method", Json::str("tools/list")),
        ]);
        let resp = handle_message(&list).unwrap();
        assert_eq!(resp.get("id").unwrap().as_str(), Some("abc"));
        let tools = resp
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
        for t in tools {
            assert_eq!(
                t.get("inputSchema").unwrap().get("type").unwrap().as_str(),
                Some("object")
            );
            assert!(t.get("description").unwrap().as_str().unwrap().len() > 20);
        }

        // Notifications never produce a response.
        let note = Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("method", Json::str("notifications/initialized")),
        ]);
        assert!(handle_message(&note).is_none());
        // Unknown method with id -> -32601; bad request -> -32600.
        let unknown = Json::obj(vec![
            ("jsonrpc", Json::str("2.0")),
            ("id", Json::Num(2.0)),
            ("method", Json::str("nope")),
        ]);
        let resp = handle_message(&unknown).unwrap();
        assert_eq!(
            resp.get("error").unwrap().get("code").unwrap().as_f64(),
            Some(-32601.0)
        );
        let bad = handle_message(&Json::Arr(vec![])).unwrap();
        assert_eq!(
            bad.get("error").unwrap().get("code").unwrap().as_f64(),
            Some(-32600.0)
        );
    }

    #[test]
    fn tool_model_dsl_returns_files_and_metrics() {
        let p = call_tool(
            "model_dsl",
            Json::obj(vec![(
                "source",
                Json::str(
                    "m = box(10, 10, 10).sub(box(4, 4, 20).translate(3, 3, -5)); export(m, \"part.stl\"); export(m, \"part.ascii.stl\"); export(m, \"part.obj\"); print(volume(m), watertight(m));",
                ),
            )]),
        )
        .unwrap();
        let result = p.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        let structured = result.get("structuredContent").unwrap();
        let files = structured.get("files").unwrap().as_array().unwrap();
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].get("name").unwrap().as_str(), Some("part.stl"));
        assert_eq!(files[0].get("format").unwrap().as_str(), Some("stl-binary"));
        assert_eq!(files[1].get("format").unwrap().as_str(), Some("stl-ascii"));
        assert_eq!(files[2].get("format").unwrap().as_str(), Some("obj"));
        assert_eq!(
            files[0]
                .get("metrics")
                .unwrap()
                .get("watertight")
                .unwrap()
                .as_bool(),
            Some(true)
        );
        let metrics = structured.get("metrics").unwrap();
        assert!((metrics.get("volume").unwrap().as_f64().unwrap() - 840.0).abs() < 1e-6);
        assert_eq!(
            structured.get("prints").unwrap().as_array().unwrap().len(),
            1
        );
        assert_eq!(
            structured.get("prints").unwrap().as_array().unwrap()[0].as_str(),
            Some("840 true")
        );
        // The tool text content mirrors the structured result.
        let text = result.get("content").unwrap().as_array().unwrap()[0]
            .get("text")
            .unwrap()
            .as_str()
            .unwrap();
        let parsed = Json::parse(text).unwrap();
        assert_eq!(parsed.get("files").unwrap().as_array().unwrap().len(), 3);
    }

    #[test]
    fn tool_model_dsl_errors_are_tool_errors() {
        let resp = call_tool(
            "model_dsl",
            Json::obj(vec![("source", Json::str("box(1, 2)"))]),
        )
        .unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(true));
        let text = result.get("content").unwrap().as_array().unwrap()[0]
            .get("text")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(text.starts_with("Error:"));
        assert!(text.contains("expects 3 argument(s)"));
        // Unknown tool is a JSON-RPC invalid-params error, not a tool result.
        let resp = call_tool("does_not_exist", Json::obj(vec![])).unwrap();
        assert_eq!(
            resp.get("error").unwrap().get("code").unwrap().as_f64(),
            Some(-32602.0)
        );
    }

    #[test]
    fn tool_export_stl_binary_and_ascii() {
        let resp = call_tool(
            "export_stl",
            Json::obj(vec![("source", Json::str("box(10, 20, 30)"))]),
        )
        .unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        let sc = result.get("structuredContent").unwrap();
        assert_eq!(sc.get("format").unwrap().as_str(), Some("binary"));
        assert_eq!(sc.get("bytes").unwrap().as_f64(), Some((84 + 600) as f64));
        assert_eq!(sc.get("encoding").unwrap().as_str(), Some("base64"));
        let data = sc.get("data").unwrap().as_str().unwrap();
        let bytes = base64_decode(data).unwrap();
        assert_eq!(bytes.len(), 84 + 600);
        let mesh = crate::io::import_stl(&bytes).unwrap();
        assert!(mesh.is_watertight());
        assert!((mesh.volume() - 6000.0).abs() < 1e-3);
        assert_eq!(
            sc.get("metrics")
                .unwrap()
                .get("triangles")
                .unwrap()
                .as_f64(),
            Some(12.0)
        );

        let resp = call_tool(
            "export_stl",
            Json::obj(vec![
                ("source", Json::str("sphere(10, 16)")),
                ("format", Json::str("ascii")),
            ]),
        )
        .unwrap();
        let sc = resp
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        assert_eq!(sc.get("format").unwrap().as_str(), Some("ascii"));
        assert_eq!(sc.get("encoding").unwrap().as_str(), Some("utf8"));
        let text = sc.get("data").unwrap().as_str().unwrap();
        assert!(text.starts_with("solid millmesh"));
        let mesh = crate::io::import_stl(text.as_bytes()).unwrap();
        assert!(mesh.is_watertight());

        let resp = call_tool(
            "export_stl",
            Json::obj(vec![("source", Json::str("box(1,1,1); print(123); 5"))]),
        )
        .unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        let sc = result.get("structuredContent").unwrap();
        assert_eq!(
            sc.get("prints").unwrap().as_array().unwrap()[0].as_str(),
            Some("123")
        );

        let resp = call_tool(
            "export_stl",
            Json::obj(vec![("source", Json::str("1 + 2"))]),
        )
        .unwrap();
        assert_eq!(
            resp.get("result")
                .unwrap()
                .get("isError")
                .unwrap()
                .as_bool(),
            Some(true)
        );
        let resp = call_tool(
            "export_stl",
            Json::obj(vec![
                ("source", Json::str("box(1,1,1)")),
                ("format", Json::str("step")),
            ]),
        )
        .unwrap();
        assert_eq!(
            resp.get("result")
                .unwrap()
                .get("isError")
                .unwrap()
                .as_bool(),
            Some(true)
        );
    }

    #[test]
    fn tool_mesh_info_all_sources() {
        let resp = call_tool(
            "mesh_info",
            Json::obj(vec![("source", Json::str("box(2, 3, 4)"))]),
        )
        .unwrap();
        let sc = resp
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        assert_eq!(sc.get("format").unwrap().as_str(), Some("dsl"));
        assert_eq!(
            sc.get("metrics").unwrap().get("volume").unwrap().as_f64(),
            Some(24.0)
        );
        assert_eq!(
            sc.get("metrics")
                .unwrap()
                .get("watertight")
                .unwrap()
                .as_bool(),
            Some(true)
        );

        let bytes = export_stl_binary(&make_box(2.0, 3.0, 4.0).unwrap());
        let b64 = base64_encode(&bytes);
        let resp = call_tool("mesh_info", Json::obj(vec![("stl_base64", Json::str(b64))])).unwrap();
        let sc = resp
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        assert_eq!(sc.get("format").unwrap().as_str(), Some("stl-binary"));
        assert!(
            (sc.get("metrics")
                .unwrap()
                .get("volume")
                .unwrap()
                .as_f64()
                .unwrap()
                - 24.0)
                .abs()
                < 1e-4
        );

        // File path source.
        let base =
            std::env::temp_dir().join(format!("millmesh-mcp-info-{}.stl", std::process::id()));
        fs::write(&base, &bytes).unwrap();
        let resp = call_tool(
            "mesh_info",
            Json::obj(vec![(
                "path",
                Json::str(base.to_string_lossy().into_owned()),
            )]),
        )
        .unwrap();
        let sc = resp
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        assert_eq!(
            sc.get("metrics")
                .unwrap()
                .get("triangles")
                .unwrap()
                .as_f64(),
            Some(12.0)
        );
        let _ = fs::remove_file(&base);

        // Bad base64 and missing args are tool errors.
        let resp = call_tool(
            "mesh_info",
            Json::obj(vec![("stl_base64", Json::str("@@@"))]),
        )
        .unwrap();
        assert_eq!(
            resp.get("result")
                .unwrap()
                .get("isError")
                .unwrap()
                .as_bool(),
            Some(true)
        );
        let resp = call_tool("mesh_info", Json::obj(vec![])).unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(true));
        let text = result.get("content").unwrap().as_array().unwrap()[0]
            .get("text")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(text.contains("provide one of"), "text: {text}");

        // Exactly one source is required: every combination of two or three
        // sources is rejected instead of silently preferring the first key.
        let mixed_cases = [
            vec![
                ("source", Json::str("box(2, 2, 2)")),
                ("path", Json::str("ignored.stl")),
            ],
            vec![
                ("source", Json::str("box(2, 2, 2)")),
                ("stl_base64", Json::str("AAAA")),
            ],
            vec![
                ("stl_base64", Json::str("AAAA")),
                ("path", Json::str("ignored.stl")),
            ],
            vec![
                ("source", Json::str("box(2, 2, 2)")),
                ("stl_base64", Json::str("AAAA")),
                ("path", Json::str("ignored.stl")),
            ],
        ];
        for args in mixed_cases {
            let resp = call_tool("mesh_info", Json::obj(args)).unwrap();
            let result = resp.get("result").unwrap();
            assert_eq!(result.get("isError").unwrap().as_bool(), Some(true));
            assert!(result.get("structuredContent").is_none());
            let text = result.get("content").unwrap().as_array().unwrap()[0]
                .get("text")
                .unwrap()
                .as_str()
                .unwrap();
            assert!(
                text.contains("exactly one is required"),
                "unexpected text: {text}"
            );
            assert!(text.contains("provide one of"), "text: {text}");
        }

        // Explicit null counts as absent, so a single real source still works.
        let resp = call_tool(
            "mesh_info",
            Json::obj(vec![
                ("source", Json::str("box(2, 2, 2)")),
                ("path", Json::Null),
            ]),
        )
        .unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        assert_eq!(
            result
                .get("structuredContent")
                .unwrap()
                .get("metrics")
                .unwrap()
                .get("volume")
                .unwrap()
                .as_f64(),
            Some(8.0)
        );
    }

    #[test]
    fn tool_csg_operations() {
        let resp = call_tool(
            "csg",
            Json::obj(vec![
                ("operation", Json::str("difference")),
                ("a", Json::str("box(10, 10, 10)")),
                ("b", Json::str("box(4, 4, 20).translate(3, 3, -5)")),
            ]),
        )
        .unwrap();
        let result = resp.get("result").unwrap();
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        let sc = result.get("structuredContent").unwrap();
        assert_eq!(sc.get("operation").unwrap().as_str(), Some("difference"));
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
            sc.get("metrics")
                .unwrap()
                .get("watertight")
                .unwrap()
                .as_bool(),
            Some(true)
        );

        let resp = call_tool(
            "csg",
            Json::obj(vec![
                ("operation", Json::str("union")),
                ("a", Json::str("box(10,10,10)")),
                ("b", Json::str("box(10,10,10).translate(5,0,0)")),
            ]),
        )
        .unwrap();
        let sc = resp
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap();
        assert!(
            (sc.get("metrics")
                .unwrap()
                .get("volume")
                .unwrap()
                .as_f64()
                .unwrap()
                - 1500.0)
                .abs()
                < 1e-6
        );

        let resp = call_tool(
            "csg",
            Json::obj(vec![
                ("operation", Json::str("bogus")),
                ("a", Json::str("box(1,1,1)")),
                ("b", Json::str("box(1,1,1)")),
            ]),
        )
        .unwrap();
        assert_eq!(
            resp.get("result")
                .unwrap()
                .get("isError")
                .unwrap()
                .as_bool(),
            Some(true)
        );
        let resp = call_tool(
            "csg",
            Json::obj(vec![
                ("operation", Json::str("union")),
                ("a", Json::str("1")),
                ("b", Json::str("box(1,1,1)")),
            ]),
        )
        .unwrap();
        assert_eq!(
            resp.get("result")
                .unwrap()
                .get("isError")
                .unwrap()
                .as_bool(),
            Some(true)
        );
    }

    #[test]
    fn stdio_framing_line_and_content_length() {
        let line_init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#;
        let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        let framed_list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        let line_ping = r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#;
        let input = format!(
            "{line_init}\n{note}\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{framed_list}{line_ping}\nnot json\n",
            framed_list.len()
        );
        let mut out = Vec::new();
        serve(Cursor::new(input.into_bytes()), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();

        // 1: newline-framed initialize response.
        let (first, rest) = text.split_once('\n').unwrap();
        let init: Json = Json::parse(first).unwrap();
        assert_eq!(init.get("id").unwrap().as_f64(), Some(1.0));
        assert_eq!(
            init.get("result")
                .unwrap()
                .get("protocolVersion")
                .unwrap()
                .as_str(),
            Some("2025-06-18")
        );
        // Notification produced nothing; next is Content-Length framed tools/list.
        assert!(rest.starts_with("Content-Length: "));
        let (headers, rest) = rest.split_once("\r\n\r\n").unwrap();
        let len: usize = headers["Content-Length: ".len()..].parse().unwrap();
        let (body, rest) = rest.split_at(len);
        let list: Json = Json::parse(body).unwrap();
        assert_eq!(list.get("id").unwrap().as_f64(), Some(2.0));
        assert_eq!(
            list.get("result")
                .unwrap()
                .get("tools")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            4
        );
        // Then newline-framed ping, then a parse error response.
        let mut lines = rest.trim_start_matches('\n').lines();
        let ping: Json = Json::parse(lines.next().unwrap()).unwrap();
        assert_eq!(ping.get("id").unwrap().as_f64(), Some(3.0));
        assert!(ping.get("result").unwrap().as_object().unwrap().is_empty());
        let parse_err: Json = Json::parse(lines.next().unwrap()).unwrap();
        assert_eq!(
            parse_err
                .get("error")
                .unwrap()
                .get("code")
                .unwrap()
                .as_f64(),
            Some(-32700.0)
        );
        assert!(lines.next().is_none());
    }
}

use millmesh::Json;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static CTR: AtomicU64 = AtomicU64::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_millmesh")
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = CTR.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "millmesh-cli-test-{}-{}-{}",
        std::process::id(),
        tag,
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

#[test]
fn eval_scalars_meshes_and_errors() {
    let o = run(&["eval", "volume(box(10, 20, 30))"]);
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "6000");

    let o = run(&["eval", "1 + 2 * 3"]);
    assert!(o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "7");

    let o = run(&["eval", "box(2, 3, 4)"]);
    assert!(o.status.success());
    let metrics = Json::parse(String::from_utf8_lossy(&o.stdout).trim()).unwrap();
    assert_eq!(metrics.get("volume").unwrap().as_f64(), Some(24.0));
    assert_eq!(metrics.get("surface_area").unwrap().as_f64(), Some(52.0));
    assert_eq!(metrics.get("triangles").unwrap().as_f64(), Some(12.0));
    assert_eq!(metrics.get("watertight").unwrap().as_bool(), Some(true));

    let o = run(&["eval", "print(volume(box(2, 2, 2)))"]);
    assert!(o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "8");

    let o = run(&["eval", "1 / 0"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("division by zero"));

    let o = run(&["eval", "box(1, 2"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("line 1"));
}

#[test]
fn run_all_examples_and_info_json() {
    let cases = [
        ("bracket", "bracket.stl", 5265.239, 2372.0),
        ("phone_stand", "phone_stand.stl", 50866.405, 756.0),
        ("vase", "vase.stl", 29401.817, 2176.0),
        ("dice", "dice.stl", 7829.662, 4824.0),
    ];
    let root = temp_dir("examples");
    for (name, stl, expected_volume, expected_tris) in cases {
        let out = root.join(name);
        let scene = format!("examples/{name}.mm");
        let out_str = out.to_string_lossy().into_owned();
        let o = run(&["run", &scene, "--out", &out_str]);
        assert!(
            o.status.success(),
            "{name} failed: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let stdout = String::from_utf8_lossy(&o.stdout);
        assert!(stdout.contains("true"), "{name} stdout: {stdout}");
        assert!(stdout.contains("exported"), "{name} stdout: {stdout}");
        let stl_path = out.join(stl);
        assert!(stl_path.exists(), "{name}: missing {}", stl_path.display());

        let stl_str = stl_path.to_string_lossy().into_owned();
        let info = run(&["info", &stl_str]);
        assert!(
            info.status.success(),
            "info {name} failed: {}",
            String::from_utf8_lossy(&info.stderr)
        );
        let parsed = Json::parse(String::from_utf8_lossy(&info.stdout).trim()).unwrap();
        assert_eq!(parsed.get("format").unwrap().as_str(), Some("stl-binary"));
        assert_eq!(
            parsed.get("watertight").unwrap().as_bool(),
            Some(true),
            "{name}"
        );
        let volume = parsed.get("volume").unwrap().as_f64().unwrap();
        assert!(
            (volume - expected_volume).abs() < 0.05,
            "{name}: volume {volume} vs {expected_volume}"
        );
        assert_eq!(
            parsed.get("triangles").unwrap().as_f64(),
            Some(expected_tris),
            "{name}"
        );
        let bbox = parsed.get("bounding_box").unwrap();
        assert_eq!(bbox.get("size").unwrap().as_array().unwrap().len(), 3);

        // Binary STL header triangle count matches the reported triangle count.
        let bytes = fs::read(&stl_path).unwrap();
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
        assert_eq!(count as f64, expected_tris, "{name}");
        assert_eq!(bytes.len(), 84 + 50 * count as usize, "{name}");
    }

    // ASCII STL and OBJ exports from the bracket scene.
    let bracket_dir = root.join("bracket");
    let ascii = bracket_dir.join("bracket.ascii.stl");
    let info = run(&["info", &ascii.to_string_lossy()]);
    assert!(info.status.success());
    let parsed = Json::parse(String::from_utf8_lossy(&info.stdout).trim()).unwrap();
    assert_eq!(parsed.get("format").unwrap().as_str(), Some("stl-ascii"));
    assert_eq!(parsed.get("watertight").unwrap().as_bool(), Some(true));
    assert!((parsed.get("volume").unwrap().as_f64().unwrap() - 5265.239).abs() < 0.05);
    let obj = fs::read_to_string(bracket_dir.join("bracket.obj")).unwrap();
    assert!(obj.contains("o millmesh"));
    assert_eq!(obj.lines().filter(|l| l.starts_with("f ")).count(), 2372);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn repl_persists_variables_and_exports() {
    let root = temp_dir("repl");
    let out = root.join("out");
    // Brackets inside /* ... */ comments are prose. They used to hold the
    // multi-line buffer open, so the following lines ran together at EOF.
    let script = format!(
        "/* ( [ */\nb = box(10, 10, 4);\nvolume(b)\n:vars\n:out {}\nexport(b, \"b.stl\");\n:reset\n:vars\n/* ) */\nvolume(box(1, 1, 1))\n:quit\n",
        out.to_string_lossy()
    );
    let mut child = Command::new(bin())
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success());
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.contains("\"volume\": 400"), "stdout: {stdout}");
    assert!(stdout.contains("400"), "stdout: {stdout}");
    assert!(
        stdout.contains("b = mesh (12 triangles, volume 400)"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("exported b.stl (stl-binary"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("environment cleared"), "stdout: {stdout}");
    assert!(stdout.contains("(no variables)"), "stdout: {stdout}");
    assert!(stdout.trim_end().ends_with('1'), "stdout: {stdout}");
    assert!(out.join("b.stl").exists());
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(stderr.is_empty(), "stderr: {stderr}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn utf8_bom_scene_is_accepted() {
    let root = temp_dir("bom");
    let scene = root.join("bom.mm");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"m = box(2, 3, 4);\nprint(volume(m));\nexport(m, \"bom.stl\");\n");
    fs::write(&scene, bytes).unwrap();
    let out = root.join("out");
    let o = run(&[
        "run",
        scene.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        o.status.success(),
        "BOM scene failed: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.lines().any(|l| l == "24"), "stdout: {stdout}");
    assert!(stdout.contains("bom.stl"), "stdout: {stdout}");
    assert!(out.join("bom.stl").exists());

    // Same handling for an expression passed directly to eval.
    let o = run(&["eval", "\u{feff}volume(box(1, 2, 3))"]);
    assert!(
        o.status.success(),
        "BOM eval failed: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "6");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn help_version_and_cli_errors() {
    // Running with no arguments should print usage and exit cleanly, matching --help.
    let o = run(&[]);
    assert!(o.status.success());
    assert!(o.stderr.is_empty());
    let usage = String::from_utf8_lossy(&o.stdout);
    assert!(usage.contains("USAGE:"));
    assert!(usage.contains("millmesh run <scene.mm>"));

    let o = run(&["--version"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).starts_with("millmesh 0.1.0"));

    let o = run(&["--help"]);
    assert!(o.status.success());
    let help = String::from_utf8_lossy(&o.stdout);
    assert!(help.contains("millmesh run <scene.mm>"));
    assert!(help.contains("millmesh mcp"));

    let o = run(&["run", "does_not_exist.mm"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read"));

    let o = run(&["info", "does_not_exist.stl"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read"));

    let root = temp_dir("badinfo");
    let bad = root.join("bad.stl");
    fs::write(&bad, b"not an stl").unwrap();
    let o = run(&["info", &bad.to_string_lossy()]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("unrecognized STL"));
    let _ = fs::remove_dir_all(&root);

    let o = run(&["frobnicate"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("unknown command"));

    let o = run(&["run", "examples/vase.mm", "--bogus"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("unknown option"));
}

#[test]
fn out_flag_equals_form_and_missing_value_are_handled() {
    let root = temp_dir("outeq");
    let out_str = root.to_string_lossy().into_owned();
    let flag = format!("--out={out_str}");
    let o = run(&["eval", "export(box(2, 3, 4), \"b.stl\")", &flag]);
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(root.join("b.stl").exists());

    let o = run(&["eval", "1 + 1", "--out="]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("--out requires a directory"));

    let o = run(&["eval", "1 + 1", "--out"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("--out requires a directory"));
    let _ = fs::remove_dir_all(&root);
}

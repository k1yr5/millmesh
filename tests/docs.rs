//! Regression checks that keep the user-facing docs runnable and aligned with
//! the shipped binary. Every ```mm block in docs/DSL_GUIDE.md, docs/SHOWCASE.md
//! and README.md is executed verbatim through the real `millmesh run` command;
//! the SHOWCASE metrics are checked against both the engine and the numbers
//! printed in the page's tables.

use millmesh::Json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

static CTR: AtomicU64 = AtomicU64::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_millmesh")
}

fn mm_blocks(markdown: &str) -> Vec<String> {
    let normalized = markdown.replace("\r\n", "\n");
    let mut blocks = Vec::new();
    let mut rest = normalized.as_str();
    while let Some(start) = rest.find("```mm\n") {
        let after = &rest[start + "```mm\n".len()..];
        let Some(end) = after.find("```") else {
            break;
        };
        blocks.push(after[..end].to_string());
        rest = &after[end + 3..];
    }
    blocks
}

struct Run {
    stdout: String,
    dir: PathBuf,
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn run_scene(tag: &str, source: &str) -> Result<Run, String> {
    let n = CTR.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "millmesh-docs-{}-{}-{}-{}",
        std::process::id(),
        tag,
        n,
        nanos
    ));
    fs::create_dir_all(&dir).map_err(|e| format!("{tag}: cannot create temp dir: {e}"))?;
    let scene = dir.join("scene.mm");
    fs::write(&scene, source).map_err(|e| format!("{tag}: cannot write scene: {e}"))?;
    let out_dir = dir.join("out");
    let output = Command::new(bin())
        .args([
            "run",
            scene.to_str().ok_or("scene path is not UTF-8")?,
            "--out",
            out_dir.to_str().ok_or("out path is not UTF-8")?,
        ])
        .output()
        .map_err(|e| format!("{tag}: cannot launch millmesh: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{tag}: millmesh run failed ({})\nstderr: {}\n--- scene ---\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
            source
        ));
    }
    Ok(Run {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        dir,
    })
}

fn run_parallel(prefix: &str, blocks: &[String]) -> Vec<Run> {
    let handles: Vec<_> = blocks
        .iter()
        .enumerate()
        .map(|(i, block)| {
            let tag = format!("{prefix}-{i}");
            let source = block.clone();
            thread::spawn(move || run_scene(&tag, &source))
        })
        .collect();
    handles
        .into_iter()
        .map(|h| match h.join() {
            Ok(Ok(run)) => run,
            Ok(Err(e)) => panic!("{e}"),
            Err(_) => panic!("{prefix}: scene thread panicked"),
        })
        .collect()
}

fn metrics_from_stdout(stdout: &str) -> Json {
    let line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("no metrics JSON line in stdout: {stdout:?}"));
    Json::parse(line.trim()).unwrap_or_else(|e| panic!("bad metrics JSON ({e}): {line}"))
}

fn check_metric(_metrics: &Json, name: &str, actual: f64, expected: f64, rel_tol: f64) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= rel_tol * expected.abs().max(1.0),
        "{name}: got {actual}, expected {expected} (delta {delta})"
    );
}

#[test]
fn dsl_guide_blocks_run_and_match_documented_numbers() {
    let path = PathBuf::from("docs/DSL_GUIDE.md");
    let guide = fs::read_to_string(&path).unwrap();
    let blocks = mm_blocks(&guide);
    assert!(
        blocks.len() >= 7,
        "expected at least 7 mm blocks in docs/DSL_GUIDE.md, found {}",
        blocks.len()
    );
    let runs = run_parallel("guide", &blocks);
    let index_of = |needle: &str| -> usize {
        blocks
            .iter()
            .position(|b| b.contains(needle))
            .unwrap_or_else(|| panic!("DSL_GUIDE.md is missing the '{needle}' scene"))
    };

    // hello.mm: measured numbers quoted in the guide.
    let hello = &runs[index_of("// hello.mm")];
    let m = metrics_from_stdout(&hello.stdout);
    check_metric(
        &m,
        "hello volume",
        m.get("volume").unwrap().as_f64().unwrap(),
        3859.534968148387,
        1e-9,
    );
    check_metric(
        &m,
        "hello area",
        m.get("surface_area").unwrap().as_f64().unwrap(),
        2237.91044197573,
        1e-9,
    );
    assert_eq!(m.get("triangles").unwrap().as_f64(), Some(484.0));
    assert_eq!(m.get("vertices").unwrap().as_f64(), Some(242.0));
    assert_eq!(m.get("watertight").unwrap().as_bool(), Some(true));
    assert_eq!(
        m.get("bounding_box")
            .unwrap()
            .get("size")
            .unwrap()
            .to_string(),
        "[40,20,5]"
    );
    assert_eq!(
        hello.dir.join("out/hello.stl").metadata().unwrap().len(),
        24_284
    );

    // values.mm
    let values = &runs[index_of("// values.mm")];
    assert!(
        values.stdout.contains("59 2.35"),
        "stdout: {}",
        values.stdout
    );
    assert!(values
        .stdout
        .contains("true M4 clearance [[0, 0], [10, 0], [10, 5], [0, 5]]"));

    // primitives.mm
    let primitives = &runs[index_of("// primitives.mm")];
    assert!(primitives
        .stdout
        .contains("7057.234103728344 2000 1503.6617343750006"));
    assert!(primitives
        .stdout
        .contains("true 48 258.81904510252065 1677.1474122643306 500"));

    // transforms.mm
    let transforms = &runs[index_of("// transforms.mm")];
    assert!(transforms.stdout.contains("[[0, 0, 0], [10, 10, 10]] 1000"));
    assert!(transforms.stdout.contains("1000 8000 24000"));
    assert!(transforms.stdout.contains("-10"));

    // csg.mm
    let csg = &runs[index_of("// csg.mm")];
    let m = metrics_from_stdout(&csg.stdout);
    check_metric(
        &m,
        "csg volume",
        m.get("volume").unwrap().as_f64().unwrap(),
        22318.88392355613,
        1e-9,
    );
    check_metric(
        &m,
        "csg area",
        m.get("surface_area").unwrap().as_f64().unwrap(),
        6633.645478578692,
        1e-9,
    );
    assert_eq!(m.get("triangles").unwrap().as_f64(), Some(1000.0));
    assert_eq!(m.get("vertices").unwrap().as_f64(), Some(500.0));
    assert_eq!(m.get("watertight").unwrap().as_bool(), Some(true));
    assert_eq!(
        csg.dir.join("out/csg_block.stl").metadata().unwrap().len(),
        50_084
    );

    // io.mm: every documented export spelling writes the expected file.
    let io = &runs[index_of("// io.mm")];
    assert!(io.stdout.contains("6000"));
    assert!(io.stdout.contains("true 12 8 2200"));
    let m = metrics_from_stdout(&io.stdout);
    assert_eq!(m.get("volume").unwrap().as_f64(), Some(6000.0));
    assert_eq!(m.get("surface_area").unwrap().as_f64(), Some(2200.0));
    for file in [
        "a.stl",
        "b.ascii.stl",
        "c.obj",
        "d.stl",
        "e.stl",
        "f.stl",
        "sub/dir/i.stl",
    ] {
        let p = io.dir.join("out").join(file);
        assert!(p.is_file(), "io.mm did not export {file}");
    }
    assert_eq!(
        fs::read(io.dir.join("out/a.stl")).unwrap().len(),
        84 + 50 * 12
    );
    let obj = fs::read_to_string(io.dir.join("out/c.obj")).unwrap();
    assert_eq!(obj.lines().filter(|l| l.starts_with("f ")).count(), 12);
    let ascii = fs::read_to_string(io.dir.join("out/b.ascii.stl")).unwrap();
    assert!(ascii.starts_with("solid millmesh"));

    // plate.mm
    let plate = &runs[index_of("// plate.mm")];
    let m = metrics_from_stdout(&plate.stdout);
    check_metric(
        &m,
        "plate volume",
        m.get("volume").unwrap().as_f64().unwrap(),
        7419.712444740522,
        1e-9,
    );
    check_metric(
        &m,
        "plate area",
        m.get("surface_area").unwrap().as_f64().unwrap(),
        4072.9389913070213,
        1e-9,
    );
    assert_eq!(m.get("triangles").unwrap().as_f64(), Some(9830.0));
    assert_eq!(m.get("vertices").unwrap().as_f64(), Some(4907.0));
    assert_eq!(m.get("watertight").unwrap().as_bool(), Some(true));
    assert_eq!(
        m.get("bounding_box")
            .unwrap()
            .get("size")
            .unwrap()
            .to_string(),
        "[50,30,6]"
    );
    assert_eq!(
        plate.dir.join("out/plate.stl").metadata().unwrap().len(),
        491_584
    );

    // The guide's tables quote the same numbers we just measured.
    for token in [
        "3859.535",
        "2237.910",
        "22318.88392355613",
        "7419.7124",
        "4072.9390",
        "491,584",
    ] {
        assert!(
            guide.contains(token),
            "DSL_GUIDE.md is missing measured value {token}"
        );
    }
    assert!(
        !guide.contains("newline- or semicolon-separated")
            && !guide.contains("Every primitive is centred")
            && !guide.contains("1e-5"),
        "DSL_GUIDE.md contains an outdated convention or tolerance"
    );
}

#[test]
fn showcase_blocks_run_and_match_measured_tables() {
    let path = PathBuf::from("docs/SHOWCASE.md");
    let showcase = fs::read_to_string(&path).unwrap();
    let blocks = mm_blocks(&showcase);
    assert_eq!(
        blocks.len(),
        5,
        "docs/SHOWCASE.md must contain exactly 5 mm blocks"
    );

    struct Expected {
        name: &'static str,
        stl: &'static str,
        volume: f64,
        area: f64,
        tris: f64,
        verts: f64,
        bbox: [f64; 3],
        stl_bytes: u64,
        doc_tokens: &'static [&'static str],
    }
    let expected = [
        Expected {
            name: "bracket",
            stl: "bracket.stl",
            volume: 24611.70132346929,
            area: 10134.175394512496,
            tris: 7134.0,
            verts: 3561.0,
            bbox: [60.0, 34.0, 44.0],
            stl_bytes: 356_784,
            doc_tokens: &["24,612", "10,134", "[60, 34, 44]", "7,134", "356,784"],
        },
        Expected {
            name: "stand",
            stl: "stand.stl",
            volume: 223810.77992277997,
            area: 26279.96146077383,
            tris: 212.0,
            verts: 108.0,
            bbox: [72.0, 84.0, 74.0],
            stl_bytes: 10_684,
            doc_tokens: &["223,811", "26,280", "[72, 84, 74]", "212", "10,684"],
        },
        Expected {
            name: "dice",
            stl: "dice.stl",
            volume: 7829.662333333326,
            area: 2562.632407409508,
            tris: 4824.0,
            verts: 2414.0,
            bbox: [20.0, 20.0, 20.0],
            stl_bytes: 241_284,
            doc_tokens: &["7,830", "2,563", "[20, 20, 20]", "4,824", "241,284"],
        },
        Expected {
            name: "vase",
            stl: "vase.stl",
            volume: 103601.26096320013,
            area: 39829.01416692554,
            tris: 500.0,
            verts: 252.0,
            bbox: [68.0, 68.0, 90.0],
            stl_bytes: 25_084,
            doc_tokens: &["103,601", "39,829", "[68, 68, 90]", "500", "25,084"],
        },
        Expected {
            name: "enclosure",
            stl: "enclosure.stl",
            volume: 35824.06993629707,
            area: 28404.35240375368,
            tris: 1928.0,
            verts: 954.0,
            bbox: [90.0, 64.0, 30.0],
            stl_bytes: 96_484,
            doc_tokens: &["35,824", "28,404", "[90, 64, 30]", "1,928", "96,484"],
        },
    ];

    let runs = run_parallel("showcase", &blocks);
    for (i, (run, exp)) in runs.iter().zip(expected.iter()).enumerate() {
        let m = metrics_from_stdout(&run.stdout);
        let name = format!("showcase #{} {}", i + 1, exp.name);
        assert_eq!(m.get("watertight").unwrap().as_bool(), Some(true), "{name}");
        check_metric(
            &m,
            &format!("{name} volume"),
            m.get("volume").unwrap().as_f64().unwrap(),
            exp.volume,
            1e-9,
        );
        check_metric(
            &m,
            &format!("{name} area"),
            m.get("surface_area").unwrap().as_f64().unwrap(),
            exp.area,
            1e-9,
        );
        assert_eq!(
            m.get("triangles").unwrap().as_f64(),
            Some(exp.tris),
            "{name}"
        );
        assert_eq!(
            m.get("vertices").unwrap().as_f64(),
            Some(exp.verts),
            "{name}"
        );
        let size = m
            .get("bounding_box")
            .unwrap()
            .get("size")
            .unwrap()
            .as_array()
            .unwrap();
        for k in 0..3 {
            assert!(
                (size[k].as_f64().unwrap() - exp.bbox[k]).abs() < 1e-9,
                "{name}: bbox size {size:?} vs {:?}",
                exp.bbox
            );
        }

        let stl_path = run.dir.join("out").join(exp.stl);
        let bytes = fs::read(&stl_path)
            .unwrap_or_else(|e| panic!("{name}: missing {}: {e}", stl_path.display()));
        assert_eq!(bytes.len() as u64, exp.stl_bytes, "{name}: STL byte size");
        // Independent round trip through the library importer.
        let mesh = millmesh::import_stl(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            mesh.is_watertight(),
            "{name}: exported STL is not watertight"
        );
        assert_eq!(
            mesh.faces.len() as f64,
            exp.tris,
            "{name}: STL triangle count"
        );
        assert!(
            (mesh.volume() - exp.volume).abs() <= 0.01 * exp.volume.abs().max(1.0),
            "{name}: STL volume {} vs {}",
            mesh.volume(),
            exp.volume
        );

        // The page's summary and per-part tables must quote the measured values.
        for token in exp.doc_tokens {
            assert!(
                showcase.contains(token),
                "docs/SHOWCASE.md is missing measured value {token:?} for {}",
                exp.name
            );
        }
    }
    assert!(
        !showcase.contains("Syntax:** The scenes use the canonical `.mm` surface")
            && !showcase.contains("analytic\n>   estimates"),
        "docs/SHOWCASE.md still contains the old estimates disclaimer"
    );
}

#[test]
fn readme_runnable_blocks_and_typo_guard() {
    let readme = fs::read_to_string("README.md").unwrap();
    let blocks = mm_blocks(&readme);
    assert!(
        blocks.len() >= 2,
        "README.md should keep runnable mm examples"
    );
    let runs = run_parallel("readme", &blocks);
    let has_volume = |stdout: &str, expected: f64| -> bool {
        stdout.lines().any(|line| {
            line.trim()
                .parse::<f64>()
                .map(|v| (v - expected).abs() < 1e-6)
                .unwrap_or(false)
        })
    };
    assert!(
        runs.iter().any(|r| {
            has_volume(&r.stdout, 5265.239146911092) && r.dir.join("out/bracket.stl").is_file()
        }),
        "the README bracket scene should print its measured volume and export bracket.stl"
    );
    assert!(
        runs.iter()
            .any(|r| has_volume(&r.stdout, 4576.380345031424)),
        "the README minimal bracket scene should print its measured volume"
    );
    assert!(
        !readme.contains("tools/mesh_info"),
        "README.md has the tools/mesh_info typo again"
    );
    assert!(
        readme.contains("The `mesh_info` tool"),
        "README.md should name the mesh_info tool"
    );
}

#[test]
fn docs_have_no_nul_bytes_or_stale_markers() {
    for file in [
        "README.md",
        "docs/DSL_GUIDE.md",
        "docs/SHOWCASE.md",
        "docs/FAQ.md",
        "docs/DEMO_SCRIPT.md",
    ] {
        let bytes = fs::read(file).unwrap_or_else(|e| panic!("cannot read {file}: {e}"));
        assert!(!bytes.contains(&0), "{file} contains a NUL byte");
        let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{file} is not UTF-8: {e}"));
        assert!(
            !text.contains('\u{feff}'),
            "{file} contains an embedded BOM character"
        );
    }
    let faq = fs::read_to_string("docs/FAQ.md").unwrap();
    assert!(
        !faq.contains("-20…20") && !faq.contains("1e-5 model"),
        "docs/FAQ.md contains outdated placement or tolerance text"
    );
    assert!(
        faq.contains("x = 0…40"),
        "FAQ Q6 should describe grounded box coordinates"
    );
    let demo = fs::read_to_string("docs/DEMO_SCRIPT.md").unwrap();
    assert!(
        demo.contains("prints nothing at startup") && demo.contains("--out out"),
        "DEMO_SCRIPT.md should describe silent MCP startup and real --out usage"
    );
    let glossary = fs::read_to_string("extras/glossary.md").unwrap();
    assert!(
        !glossary.contains("1e-5") && glossary.contains("`2e-6`"),
        "extras/glossary.md contains outdated watertight tolerance text"
    );
}

/// GitHub-style heading anchor: lowercase, punctuation dropped, spaces become hyphens.
fn heading_anchor(title: &str) -> String {
    let mut anchor = String::new();
    for ch in title.trim().to_lowercase().chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            anchor.push(ch);
        } else if ch == ' ' {
            anchor.push('-');
        }
    }
    anchor
}

/// Heading text with inline markup removed: links keep their label, code ticks
/// and emphasis markers are dropped.
fn heading_text(raw: &str) -> String {
    let mut text = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '[' => {
                let mut label = String::new();
                let mut closed = false;
                for next in chars.by_ref() {
                    if next == ']' {
                        closed = true;
                        break;
                    }
                    label.push(next);
                }
                if closed && chars.peek() == Some(&'(') {
                    for next in chars.by_ref() {
                        if next == ')' {
                            break;
                        }
                    }
                    text.push_str(&label);
                } else {
                    text.push('[');
                    text.push_str(&label);
                }
            }
            '`' | '*' | '~' => {}
            other => text.push(other),
        }
    }
    text.trim().to_string()
}

/// Heading anchors a markdown file exposes, with `-1`, `-2`, ... for duplicates.
fn heading_anchors(markdown: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut fenced = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let level = trimmed.chars().take_while(|c| *c == '#').count();
        if !(1..=6).contains(&level) {
            continue;
        }
        let rest = &trimmed[level..];
        if !rest.starts_with(' ') {
            continue;
        }
        let title = rest.trim().trim_end_matches('#').trim();
        let base = heading_anchor(&heading_text(title));
        if base.is_empty() {
            continue;
        }
        let count = seen.entry(base.clone()).or_insert(0);
        if *count == 0 {
            anchors.push(base);
        } else {
            anchors.push(format!("{base}-{count}"));
        }
        *count += 1;
    }
    anchors
}

/// Link targets on one line, ignoring inline code spans and external URLs.
fn inline_link_targets(line: &str) -> Vec<String> {
    let mut without_code = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            without_code.push(ch);
        }
    }
    let mut targets = Vec::new();
    let mut search = 0;
    while let Some(found) = without_code[search..].find("](") {
        let start = search + found + 2;
        let Some(len) = without_code[start..].find(')') else {
            break;
        };
        let target = without_code[start..start + len].trim();
        if !target.is_empty()
            && !target.starts_with("http://")
            && !target.starts_with("https://")
            && !target.starts_with("mailto:")
        {
            targets.push(target.to_string());
        }
        search = start + len + 1;
    }
    targets
}

#[test]
fn internal_markdown_anchors_resolve() {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(".").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path);
        }
    }
    for entry in fs::read_dir("docs").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path);
        }
    }
    files.sort();
    assert!(files.len() > 2, "expected to find markdown docs to check");

    let mut cache: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut broken = Vec::new();
    for file in &files {
        let markdown = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
        let mut fenced = false;
        for (index, line) in markdown.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            for target in inline_link_targets(line) {
                let Some((path, anchor)) = target.split_once('#') else {
                    continue;
                };
                if anchor.is_empty() {
                    continue;
                }
                let target_file = if path.is_empty() {
                    file.clone()
                } else {
                    file.parent().unwrap_or_else(|| Path::new("")).join(path)
                };
                if target_file.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                let key = target_file.to_string_lossy().replace('\\', "/");
                if !target_file.exists() {
                    broken.push(format!(
                        "{}:{}: {target} (missing file)",
                        file.display(),
                        index + 1
                    ));
                    continue;
                }
                let anchors = cache.entry(key).or_insert_with(|| {
                    heading_anchors(&fs::read_to_string(&target_file).unwrap_or_default())
                });
                if !anchors.iter().any(|known| known == anchor) {
                    broken.push(format!(
                        "{}:{}: {target} (no such heading)",
                        file.display(),
                        index + 1
                    ));
                }
            }
        }
    }
    assert!(
        broken.is_empty(),
        "internal doc links point at anchors that do not exist:\n{}",
        broken.join("\n")
    );
}

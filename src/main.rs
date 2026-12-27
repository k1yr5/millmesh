//! `millmesh` command-line interface: run, eval, info, repl, mcp.

use millmesh::dsl::{Runner, Value};
use millmesh::io::import_stl_with_format;
use millmesh::json::Json;
use millmesh::mcp;
use std::env;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> String {
    format!(
        "millmesh {VERSION} — sub-2 MB pure-Rust headless parametric 3D modeling for agents

USAGE:
  millmesh run <scene.mm> [--out <dir>]   Run a DSL scene and export its files
  millmesh eval \"<expr>\" [--out <dir>]    Evaluate DSL code and print the result
  millmesh info <model.stl>               Print STL metrics as JSON
  millmesh repl [--out <dir>]             Interactive DSL shell
  millmesh mcp                            Start the stdio MCP server (JSON-RPC)
  millmesh --help | --version

CONVENTIONS:
  Units are millimetres by convention; Z is up.
  box/cylinder/cone/wedge/extrude start at the origin and grow into +X/+Y/+Z.
  sphere and torus are centred on the origin. Angles are degrees.
  CSG methods: .union(x) / .add(x), .sub(x), .intersect(x).
  Transforms:  .translate(x,y,z), .rotate(x,y,z), .scale(s | x,y,z), .mirror(\"x\" | nx,ny,nz).
  Exports:     export(m, \"m.stl\") binary STL, \"m.ascii.stl\" ASCII STL, \"m.obj\" OBJ,
               or export(m, \"m.stl\", \"ascii\"); export_stl/export_ascii shortcuts.
  Imports:     import(\"m.stl\") reads binary or ASCII STL from the scene directory.

EXAMPLES:
  millmesh eval \"volume(box(10, 20, 30))\"
  millmesh run examples/bracket.mm --out out
  millmesh info out/bracket.stl
  printf '%s\\n' '{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}}' | millmesh mcp
"
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_cli(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("millmesh: {message}");
            ExitCode::from(1)
        }
    }
}

fn run_cli(args: &[String]) -> Result<ExitCode, String> {
    let Some(command) = args.first() else {
        println!("{}", usage());
        return Ok(ExitCode::SUCCESS);
    };
    match command.as_str() {
        "-h" | "--help" | "help" => {
            println!("{}", usage());
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" | "version" => {
            println!("millmesh {VERSION}");
            Ok(ExitCode::SUCCESS)
        }
        "run" => cmd_run(&args[1..]),
        "eval" => cmd_eval(&args[1..]),
        "info" => cmd_info(&args[1..]),
        "repl" => cmd_repl(&args[1..]),
        "mcp" => {
            if args.len() > 1 {
                return Err("usage: millmesh mcp (takes no arguments)".into());
            }
            mcp::serve(io::stdin().lock(), io::stdout().lock()).map_err(|e| format!("mcp: {e}"))?;
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!(
            "unknown command '{other}' (run 'millmesh --help' for usage)"
        )),
    }
}

/// Split `--out <dir>` / `--out=<dir>` options from positional arguments.
fn split_out(args: &[String], usage_line: &str) -> Result<(Vec<String>, PathBuf), String> {
    let mut positional = Vec::new();
    let mut out_dir = PathBuf::from(".");
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        if a == "--out" {
            i += 1;
            if i >= args.len() {
                return Err("--out requires a directory".into());
            }
            out_dir = PathBuf::from(&args[i]);
        } else if let Some(value) = a.strip_prefix("--out=") {
            if value.is_empty() {
                return Err("--out requires a directory".into());
            }
            out_dir = PathBuf::from(value);
        } else if a == "-h" || a == "--help" {
            println!("{}", usage());
            return Err(String::new());
        } else if a.starts_with("--") {
            return Err(format!("unknown option '{a}' (usage: {usage_line})"));
        } else {
            positional.push(a.clone());
        }
        i += 1;
    }
    Ok((positional, out_dir))
}

fn cmd_run(args: &[String]) -> Result<ExitCode, String> {
    let usage_line = "millmesh run <scene.mm> [--out <dir>]";
    let (positional, out_dir) = match split_out(args, usage_line) {
        Ok(v) => v,
        Err(e) if e.is_empty() => return Ok(ExitCode::SUCCESS),
        Err(e) => return Err(e),
    };
    if positional.len() != 1 {
        return Err(format!("usage: {usage_line}"));
    }
    let scene = Path::new(&positional[0]);
    let source =
        fs::read_to_string(scene).map_err(|e| format!("cannot read {}: {e}", scene.display()))?;
    let base_dir = scene
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("cannot create output directory {}: {e}", out_dir.display()))?;
    let mut runner = Runner::new(base_dir, &out_dir);
    let result = runner
        .run(&source)
        .map_err(|e| format!("{}: {e}", scene.display()))?;
    for line in &result.prints {
        println!("{line}");
    }
    for rec in &result.exports {
        let target = out_dir.join(rec.name.replace('/', std::path::MAIN_SEPARATOR_STR));
        println!(
            "exported {} ({}, {} bytes)",
            target.display(),
            rec.format,
            rec.bytes
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_eval(args: &[String]) -> Result<ExitCode, String> {
    let usage_line = "millmesh eval \"<expr>\" [--out <dir>]";
    let (positional, out_dir) = match split_out(args, usage_line) {
        Ok(v) => v,
        Err(e) if e.is_empty() => return Ok(ExitCode::SUCCESS),
        Err(e) => return Err(e),
    };
    if positional.len() != 1 {
        return Err(format!("usage: {usage_line}"));
    }
    let base_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut runner = Runner::new(base_dir, &out_dir);
    let result = runner.run(&positional[0]).map_err(|e| e.to_string())?;
    for line in &result.prints {
        println!("{line}");
    }
    match &result.value {
        Value::Nil => {}
        Value::Mesh(m) => println!("{}", m.metrics().to_json().pretty()),
        _ => println!("{}", result.value.display_string()),
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_info(args: &[String]) -> Result<ExitCode, String> {
    let usage_line = "millmesh info <model.stl>";
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", usage());
        return Ok(ExitCode::SUCCESS);
    }
    if args.len() != 1 {
        return Err(format!("usage: {usage_line}"));
    }
    let path = Path::new(&args[0]);
    let data = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let (mesh, format) =
        import_stl_with_format(&data).map_err(|e| format!("{}: {e}", path.display()))?;
    let metrics = mesh.metrics();
    let mut pairs: Vec<(String, Json)> = vec![
        ("file".to_string(), Json::str(path.display().to_string())),
        ("format".to_string(), Json::str(format.name())),
        ("bytes".to_string(), Json::Num(data.len() as f64)),
    ];
    if let Json::Obj(metric_pairs) = metrics.to_json() {
        pairs.extend(metric_pairs);
    }
    println!("{}", Json::Obj(pairs).pretty());
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------------------
// REPL
// ---------------------------------------------------------------------------

enum ReplFlow {
    Continue,
    Quit,
    Reset,
}

fn bracket_depth(source: &str) -> i32 {
    let mut depth = 0i32;
    let mut chars = source.chars().peekable();
    let mut in_string = false;
    let mut in_line_comment = false;
    // The lexer allows nested /* ... */ comments, so the REPL has to skip them
    // too: a parenthesis inside one is prose, not an open call waiting for input.
    let mut block_comment_depth = 0usize;
    while let Some(c) = chars.next() {
        if in_line_comment {
            if c == '\n' {
                in_line_comment = false;
            }
            continue;
        }
        if block_comment_depth > 0 {
            if c == '/' && chars.peek() == Some(&'*') {
                chars.next();
                block_comment_depth += 1;
            } else if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                block_comment_depth -= 1;
            }
            continue;
        }
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '#' => in_line_comment = true,
            '/' => match chars.peek() {
                Some(&'/') => in_line_comment = true,
                Some(&'*') => {
                    chars.next();
                    block_comment_depth = 1;
                }
                _ => {}
            },
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
    }
    depth
}

fn print_repl_help() {
    println!(
        "Enter DSL expressions or statements, e.g.\n  \
         b = box(20, 20, 4);\n  \
         volume(b)\n\
         Variables persist between lines. Multi-line input works while parentheses/brackets are open.\n\
         Commands:\n  \
         :help              show this help\n  \
         :vars              list variables\n  \
         :out [dir]         show or change the export directory\n  \
         :reset             clear all variables\n  \
         :quit              leave the REPL"
    );
}

fn execute_repl(runner: &mut Runner, source: &str) {
    match runner.run(source) {
        Ok(result) => {
            for line in &result.prints {
                println!("{line}");
            }
            match &result.value {
                Value::Nil => {}
                Value::Mesh(m) => println!("{}", m.metrics().to_json().pretty()),
                _ => println!("{}", result.value.display_string()),
            }
            for rec in &result.exports {
                println!(
                    "exported {} ({}, {} bytes)",
                    rec.name, rec.format, rec.bytes
                );
            }
        }
        Err(e) => eprintln!("error: {e}"),
    }
}

fn repl_command(runner: &mut Runner, line: &str) -> ReplFlow {
    let name = line.split_whitespace().next().unwrap_or("");
    match name {
        ":quit" | ":q" | ":exit" => ReplFlow::Quit,
        ":help" | ":h" | ":?" => {
            print_repl_help();
            ReplFlow::Continue
        }
        ":vars" => {
            let vars = runner.variables();
            if vars.is_empty() {
                println!("(no variables)");
            } else {
                for (name, summary) in vars {
                    println!("{name} = {summary}");
                }
            }
            ReplFlow::Continue
        }
        ":reset" => ReplFlow::Reset,
        ":out" => {
            let rest = line[name.len()..].trim();
            if rest.is_empty() {
                println!("out dir: {}", runner.out_dir().display());
            } else {
                runner.set_out_dir(rest);
                println!("out dir: {}", runner.out_dir().display());
            }
            ReplFlow::Continue
        }
        other => {
            eprintln!("error: unknown REPL command '{other}' (try :help)");
            ReplFlow::Continue
        }
    }
}

fn cmd_repl(args: &[String]) -> Result<ExitCode, String> {
    let usage_line = "millmesh repl [--out <dir>]";
    let (positional, out_dir) = match split_out(args, usage_line) {
        Ok(v) => v,
        Err(e) if e.is_empty() => return Ok(ExitCode::SUCCESS),
        Err(e) => return Err(e),
    };
    if !positional.is_empty() {
        return Err(format!("usage: {usage_line}"));
    }
    let base_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut runner = Runner::new(base_dir.clone(), out_dir);
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();

    if interactive {
        println!("millmesh {VERSION} REPL — headless parametric modeling");
        println!("Type :help for commands, :quit to exit.");
    }

    let mut buffer = String::new();
    loop {
        if interactive {
            let prompt = if buffer.trim().is_empty() {
                "millmesh> "
            } else {
                "   ...> "
            };
            print!("{prompt}");
            let _ = io::stdout().flush();
        }
        let mut line = String::new();
        let read = input
            .read_line(&mut line)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        if read == 0 {
            if !buffer.trim().is_empty() {
                execute_repl(&mut runner, &buffer);
            }
            break;
        }
        let trimmed_end = line.trim_end_matches(['\r', '\n']);
        if buffer.is_empty() {
            let trimmed = trimmed_end.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with(':') {
                match repl_command(&mut runner, trimmed) {
                    ReplFlow::Continue => continue,
                    ReplFlow::Quit => break,
                    ReplFlow::Reset => {
                        let out = runner.out_dir().to_path_buf();
                        runner = Runner::new(base_dir.clone(), out);
                        println!("environment cleared");
                        continue;
                    }
                }
            }
        }
        buffer.push_str(trimmed_end);
        buffer.push('\n');
        if bracket_depth(&buffer) > 0 {
            continue;
        }
        execute_repl(&mut runner, &buffer);
        buffer.clear();
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod bracket_depth_tests {
    use super::bracket_depth;

    #[test]
    fn plain_open_and_close_brackets() {
        assert_eq!(bracket_depth("box(10, 20,"), 1);
        assert_eq!(bracket_depth("box(10, 20)"), 0);
        assert_eq!(bracket_depth("a = [1, [2, 3],"), 1);
        assert_eq!(bracket_depth("a = [1, [2, 3]]"), 0);
    }

    #[test]
    fn brackets_inside_strings_are_ignored() {
        assert_eq!(bracket_depth("print(\"(not a call\")"), 0);
        assert_eq!(bracket_depth("print(\"(\")"), 0);
        // An escaped backslash ends the escape, so the quote after it closes the string.
        assert_eq!(bracket_depth("\"a\\\\\" + box(1,"), 1);
        // An escaped quote does not close the string, so the '(' stays prose.
        assert_eq!(bracket_depth("\"a\\\"(\""), 0);
    }

    #[test]
    fn brackets_inside_comments_are_ignored() {
        assert_eq!(bracket_depth("box(1, 2) # trailing ("), 0);
        assert_eq!(bracket_depth("box(1, // (\n 2,"), 1);
        assert_eq!(bracket_depth("/* ( [ */ box(1,"), 1);
        // Block comments nest, so the inner close does not end the outer comment.
        assert_eq!(bracket_depth("/* outer /* inner ) */ still ( */"), 0);
        assert_eq!(bracket_depth("/* outer /* inner */ ( */ box(1,"), 1);
        // A line comment marker inside a block comment does not hide its close.
        assert_eq!(bracket_depth("/* // */ box(1,"), 1);
    }
}

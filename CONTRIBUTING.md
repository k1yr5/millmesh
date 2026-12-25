# Contributing to millmesh

Thanks for wanting to make millmesh better. This project is small on purpose: a std-only Rust 3D modeling kernel, DSL, CLI and MCP server. Contributions that keep it sharp, honest and easy to verify are very welcome.

## Ground rules

- Be respectful. By participating you agree to follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- Security issues: follow [SECURITY.md](SECURITY.md), not public issues.
- **No third-party crates.** The library and binary must stay `std`-only. If you need JSON, base64, parsing or geometry helpers, grow the small in-repo modules instead.
- **Keep the release binary under 2 MB** and keep `Cargo.toml`'s release profile (`opt-level = "z"`, LTO, one codegen unit, strip, `panic = "abort"`).
- **No stubs or "TODO" features presented as working.** If something is partial or approximate, say so in the README and in code comments.
- Keep the scope honest: millmesh is a mesh kernel for modest parametric parts, not a B-rep CAD system or a Blender replacement.

## Development setup

Requirements: Rust 1.74 or newer (edition 2021). CI runs on Ubuntu and Windows with stable Rust.

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
cargo build --release
```

If `rustfmt` or `clippy` are missing from your toolchain: `rustup component add rustfmt clippy`.

Run the examples and inspect the results:

```bash
cargo run --release -- run examples/bracket.mm --out out
cargo run --release -- info out/bracket.stl
cargo run --release -- eval 'volume(box(10, 20, 30))'
```

Interactive DSL shell:

```bash
cargo run --release -- repl
```

## Where things live

| Path | Responsibility |
|---|---|
| `src/mesh.rs` | Indexed triangle mesh, transforms, normals, metrics, watertightness |
| `src/primitives.rs` | Box, sphere, cylinder, cone, torus, wedge, extrude/prism, revolve |
| `src/csg.rs` | BSP-tree union/difference/intersection, vertex welding, T-junction repair |
| `src/io.rs` | Binary/ASCII STL and OBJ export; binary/ASCII STL import |
| `src/json.rs` | std-only JSON parser and serializer |
| `src/dsl.rs` | Lexer, recursive-descent parser, AST, evaluator, sandboxed export/import |
| `src/mcp.rs` | stdio MCP server, framing, base64, the four tools |
| `src/main.rs` | CLI: `run`, `eval`, `info`, `repl`, `mcp` |
| `examples/*.mm` | Real runnable scenes (keep them working) |
| `tests/` | Real-binary CLI and MCP integration tests |
| `docs/`, `extras/` | Deeper guides, comparisons and agent prompt material |

## What makes a good pull request

1. **A test that fails before your change and passes after it.** Put unit tests next to the code (`#[cfg(test)] mod tests`) and integration tests in `tests/`.
2. **A note about geometry conventions.** millmesh uses millimetres by convention, Z up. `box`, `cylinder`, `cone`, `wedge` and `extrude` are grounded at the origin; `sphere` and `torus` are centred on the origin; `revolve` keeps its profile's own z values. If your change touches placement, say so explicitly and update the README.
3. **Honest metrics.** If you change CSG, primitives or exporters, add or update checks for volume, surface area, triangle counts and `is_watertight()`. If a CSG case is not watertight, do not weaken the check silently — document the limitation or fix the cause.
4. **Small diffs.** One topic per PR. Avoid drive-by formatting outside the files you touched.
5. **Docs updated when behavior changes.** The README, CLI help text and examples are part of the product. If a change invalidates a doc in `docs/` or `extras/`, mention it in the PR so a maintainer can coordinate the fix (see the note about drafts below).

### Adding or changing DSL features

- Lexer/parser code is hand-written in `src/dsl.rs`; keep error messages useful (`line X, col Y: ...`) and include line/column positions.
- Every call or method must validate argument counts and types, with errors that say what was expected and what was received.
- New built-ins need tests for: happy path, wrong arity, wrong type, and degenerate numeric inputs.
- Script file paths must stay inside the host-provided base/output directory. `sanitize_relative` rejects absolute paths, drive prefixes, colons and `..`. Do not add a bypass.
- Never use `unwrap()` on user input in the evaluator.

### Adding or changing MCP tools

- Stdout is protocol-only. Diagnostics go to stderr or, for tool failures, into the tool result (`isError: true`).
- Keep both framings working: newline-delimited JSON and `Content-Length` framed messages.
- Update `tools/list`, `README.md`, and tests in `src/mcp.rs` and `tests/mcp_stdio.rs`.
- Tools that execute DSL must run in an isolated temporary directory and clean it up.

### Adding examples

- `.mm` files in `examples/` must run with `millmesh run examples/<name>.mm --out out` and export at least one STL.
- Print useful values (volume, watertightness). Keep runtime reasonable in release; CI runs all four examples and asserts their metrics.
- Prefer real, printable parts over abstract test shapes.

## Adding dependencies

Don't. If you believe a third-party crate is essential, open an issue describing the size, license, maintenance and security impact first. The std-only property is a core feature.

## Documentation note

Some long-form files in `docs/` and `extras/` were drafted alongside the code and may describe older syntax, placement conventions or features. The README, source, tests and examples are canonical. If you spot a mismatch, a focused docs fix is welcome — do not change code behavior just to match a draft.

## Reporting bugs

Use the GitHub issue templates in `.github/ISSUE_TEMPLATE/`. A great geometry bug report includes:

- the exact `.mm` source (or Rust snippet),
- the command you ran and the full error/metrics output,
- what you expected (volume, area, bounding box, watertightness),
- OS and `millmesh --version` / `rustc --version`.

For CSG or watertightness bugs, a minimal reproduction that we can paste into `examples/` or a test is worth more than a long description.

## Feature requests and roadmap

Check the README [Roadmap](README.md#roadmap). Open an issue describing the agent workflow you are trying to unblock, the inputs you have, and what "done" looks like. "Make it like Blender" is out of scope; "add OBJ import with the same auto-detection as STL" is actionable.

## Commit and PR style

- Clear, imperative commit subjects ("Add revolve profile validation", "Fix T-junction repair on dense cuts").
- Explain the why in the PR body, plus verification commands and their results.
- Link related issues.
- By contributing, you agree your contributions are licensed under the [MIT License](LICENSE).

Thanks for helping keep millmesh tiny, fast and honest.

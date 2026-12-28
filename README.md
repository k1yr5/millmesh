# millmesh

[![CI](https://img.shields.io/badge/CI-passing-brightgreen)](.github/workflows/ci.yml)
[![tests](https://img.shields.io/badge/tests-93%20passing-brightgreen)](#tests)
[![release binary](https://img.shields.io/badge/release%20binary-351%20KiB-blue)](#benchmarks)
[![dependencies](https://img.shields.io/badge/dependencies-0-blueviolet)](#architecture)
[![MCP](https://img.shields.io/badge/MCP-stdio-8a2be2)](#mcp-server)
[![license](https://img.shields.io/badge/license-MIT-green)](LICENSE)

## Blender is 400 MB. Your agent needs 1 MB.

**millmesh is a sub-2 MB, pure-Rust, zero-dependency 3D modeling engine for AI agents.**
It gives an agent a real CAD kernel in one small binary: parametric primitives, transforms, CSG booleans, measurements, a small `.mm` expression language, STL/OBJ export, STL import, a batch CLI, an interactive REPL, and a stdio MCP server.

No Python environment. No browser. No GPU. No third-party crates. Just `std` and geometry.

```
$ cargo build --release
$ ./target/release/millmesh eval 'volume(box(10, 20, 30))'
6000
$ ./target/release/millmesh run examples/bracket.mm --out out
5265.239146911092
true 2372
exported out/bracket.stl (stl-binary, 118684 bytes)
exported out/bracket.ascii.stl (stl-ascii, 536125 bytes)
exported out/bracket.obj (obj, 214412 bytes)
```

Measured release binary on Windows 11 x86_64 MSVC: **359,424 bytes (351 KiB)** — about 0.34 MiB. See [Benchmarks](#benchmarks).

---

## Why now: the December 2026 sculta wave

The sculta wave proved something important: coding agents are ready to design physical parts, and they want a **headless, code-first, pure-Rust** engine rather than a desktop GUI. In December 2026 that wave was adding roughly **+9.3k GitHub stars per month**, with sculta passing **~37k stars**.

But agents rarely need a full rendering suite to make a bracket, a phone stand, a dice masterset or a vase. They need:

1. a **tiny, offline binary** that installs anywhere and starts in milliseconds;
2. **structured measurements** (volume, area, bounding box, watertightness) so they can check their own work;
3. **native tool surfaces** — a scriptable CLI and MCP — not a GUI they have to pretend to click;
4. **printable output** — binary STL, ASCII STL, OBJ — from a permissive license they can embed.

millmesh is an MIT-licensed, std-only mesh kernel aimed at exactly that gap. It is not a replacement for sculta, Blender, OpenSCAD, CadQuery or manifold3d; it is a sharp, small tool for headless parametric parts and agent workflows. For the longer, sourced comparison see [docs/COMPARISON.md](docs/COMPARISON.md).

---

## Features

- **Primitives** — `box(w,d,h)`, `sphere(r,segments)`, `cylinder(r,h,segments)`, `cone(r,h,segments)`, `torus(R,r,segR,rSeg)`, `wedge(w,d,h)`, `extrude(polygon_2d, height)` / `prism(...)`, and `revolve(profile_rz, segments)` for turned forms like vases.
- **Transforms** — `.translate(x,y,z)`, `.rotate(rx,ry,rz)` (degrees), `.scale(s)` or `.scale(sx,sy,sz)`, `.mirror("x" | "y" | "z" | normal)`; mirrors and negative scales reverse winding automatically.
- **CSG booleans** — `.union(x)` / `.add(x)`, `.sub(x)` / `.subtract(x)` / `.difference(x)`, `.intersect(x)` / `.intersection(x)`, plus top-level `union(a,b)`, `difference(a,b)`, `intersection(a,b)`. Implemented with BSP trees and T-junction repair; no voxel grid, no resolution knob.
- **Measurements** — volume (signed tetrahedron sum), surface area, bounding box, triangle/vertex counts, and a manifold `watertight` check.
- **`.mm` DSL** — recursive-descent parser with variables, assignments, function calls, method chaining, arithmetic (`+ - * / %`, unary minus, parentheses), comments (`//`, `#`, `/* ... */`), strings, booleans and nested lists. Real parse and runtime errors with line/column positions.
- **I/O** — binary STL, ASCII STL and OBJ export; binary STL round-trip import plus ASCII STL import. Normals are computed from geometry on demand.
- **CLI** — `run`, `eval`, `info`, `repl`, `mcp`. `repl` keeps variables between lines and supports `:vars`, `:out`, `:reset`, `:quit`.
- **MCP server** — stdio JSON-RPC 2.0 (newline-delimited, with optional `Content-Length` framing support). Tools: `model_dsl`, `export_stl`, `mesh_info`, `csg`.
- **Examples that run** — `bracket.mm`, `phone_stand.mm`, `dice.mm`, `vase.mm`. All four were executed with the release binary; every exported STL passed the kernel's watertight check.
- **Zero third-party crates** — only the Rust standard library. JSON, base64, STL parsing and the language implementation are all in this repository.

---

## Quick start

Requirements: Rust 1.74 or newer (edition 2021). Windows, Linux and macOS are supported; CI runs on Ubuntu and Windows.

```bash
git clone https://github.com/k1yr5/millmesh.git millmesh
cd millmesh
cargo build --release

# Linux/macOS
./target/release/millmesh --version
# Windows
.\target\release\millmesh.exe --version
```

Try it immediately:

```bash
millmesh eval 'volume(box(10, 20, 30))'          # 6000
millmesh eval 'box(2, 3, 4)'                      # metrics JSON
millmesh run examples/bracket.mm --out out       # exports STL + ASCII STL + OBJ
millmesh info out/bracket.stl                    # metrics JSON from binary STL
millmesh repl                                    # interactive shell
millmesh mcp                                     # stdio MCP server
```

> Use `./target/release/millmesh` (or `millmesh.exe` on Windows) if the binary is not on your `PATH`.

---

## The `.mm` DSL

A `.mm` scene is plain text. This is the minimal bracket example from the brief:

```mm
// 40 x 30 x 4 mm plate with two 6 mm bolt holes
bracket = box(40, 30, 4)
    .sub(cylinder(3, 10).translate(10, 10, 0))
    .sub(cylinder(3, 10).translate(30, 10, 0));

export(bracket, "bracket.stl");
print(volume(bracket));
```

`box` starts at the origin, so the plate spans `x = 0..40`, `y = 0..30`, `z = 0..4`. Both holes at `(10, 10)` and `(30, 10)` land inside the plate; their cylinders extend from `z = 0` to `z = 10`, cutting through the 4 mm plate. The result is watertight and has volume ≈ `4576.4` (4,800 minus two 24-sided holes; the exact test checks the polygonal value `4800 - 2 * (0.5 * 24 * 3² * sin(2π/24)) * 4`).

The full [examples/bracket.mm](examples/bracket.mm) adds an upright tab and a lightening slot:

```mm
base = box(40, 30, 4);
upright = box(40, 4, 18).translate(0, 26, 0);
holes = cylinder(3, 12).translate(10, 10, 0)
    .union(cylinder(3, 12).translate(30, 10, 0));
slot = cylinder(5, 60, 32).rotate(0, 90, 0).translate(-10, 28, 10);
bracket = base.union(upright).sub(holes).sub(slot);
export(bracket, "bracket.stl");
export_ascii(bracket, "bracket.ascii.stl");
export(bracket, "bracket.obj");
print(volume(bracket));
```

Measured output: `5265.239146911092` (volume, mm³), `true 2372` (watertight, triangle count).

### Conventions

- **Units:** millimetres by convention. Volumes are mm³, areas mm². Geometric tolerances are in model units.
- **Axes:** Z is up, right-handed coordinates.
- **Placement:**
  - `box`, `cylinder`, `cone`, `wedge` and `extrude`/`prism` are **grounded at the origin**: they grow into `+X`, `+Y`, `+Z`. `box(w,d,h)` spans `x∈[0,w], y∈[0,d], z∈[0,h]`; `cylinder(r,h)` spans `z∈[0,h]` centred on the Z axis; `wedge(w,d,h)` has full height at `y=0` and tapers to zero at `y=d`.
  - `sphere(r)` and `torus(R,r)` are **centred on the origin**.
  - `revolve(profile, segments)` rotates a closed 2D `(r, z)` profile around the Z axis and keeps the profile's own z values. Points with `r = 0` collapse onto the axis, so a closed floor is possible.
- **Rotation:** `.rotate(rx, ry, rz)` takes degrees and applies X, then Y, then Z about fixed world axes.
- **Immutability:** every method returns a new mesh; nothing is modified in place.
- **Defaults:** `sphere(r)` / `cylinder(r,h)` / `cone(r,h)` / `revolve(p)` use 24/24/24/32 segments; `torus(R,r)` uses 32 and 16. Sphere latitude bands are `max(2, segments / 2)`.
- **Statements:** assignments (`name = expr;`) and expressions are separated by semicolons; a trailing semicolon on the final statement is optional. `eval` and the REPL accept a single expression without one.
- **Comments:** `// line`, `# line`, and nested `/* block */`.
- **Strings:** double-quoted with `\n \t \r \\ \" \' \/ \0` and `\uXXXX` escapes.
- **Values:** numbers, strings, booleans (`true`, `false`), meshes, nested lists (used by `extrude`/`revolve`), and `nil` (result of `print`/`export`).

### Built-in functions and methods

| Area | Surface |
|---|---|
| Primitives | `box(w,d,h)`, `sphere(r[,seg])`, `cylinder(r,h[,seg])`, `cone(r,h[,seg])`, `torus(R,r[,segR[,rSeg]])`, `wedge(w,d,h)`, `extrude(poly,height)`, `prism(poly,height)`, `revolve(profile[,segments])` (default 32) |
| Mesh methods | `.translate(x,y,z)`, `.rotate(rx,ry,rz)`, `.scale(s)` / `.scale(sx,sy,sz)`, `.mirror("x"｜"y"｜"z"｜[nx,ny,nz])` / `.mirror(nx,ny,nz)` |
| CSG | `.union(x)` / `.add(x)`, `.sub(x)` / `.subtract(x)` / `.difference(x)`, `.intersect(x)` / `.intersection(x)`; top-level `union/add(a,b)`, `difference/subtract(a,b)`, `intersection/intersect(a,b)` |
| Queries | `volume(m)`, `surface_area(m)` / `area(m)`, `triangles(m)`, `vertices(m)`, `watertight(m)` / `is_watertight(m)`, `bbox(m)` → `[[minx,miny,minz],[maxx,maxy,maxz]]` |
| Output | `print(a, ...)`; `export(m, "path"[, "stl"｜"binary"｜"ascii"｜"obj"])`; `export_stl(m, "path")` (binary); `export_ascii(m, "path")` |
| Input | `import("path.stl")` / `import_stl("path.stl")` auto-detects binary or ASCII STL |
| Operators | `+ - * / %`, unary `+ -`, parentheses; standard precedence; division/modulo by zero are errors |

Export format rules:

- `export(m, "part.stl")` → binary STL.
- `export(m, "part.ascii.stl")` or `export(m, "part.stl", "ascii")` → ASCII STL.
- `export(m, "part.obj")` or `export(m, "part", "obj")` → Wavefront OBJ with per-face normals (`f v//vn v//vn v//vn`).
- Exports resolve relative to `--out` (default `.`); parent directories are created.
- Imports resolve relative to the scene file's directory.
- Script paths are sandboxed: absolute paths, drive prefixes, `:` and `..` traversal are rejected so a DSL script cannot read or write outside the directories the host chose for it.
- `eval` and `model_dsl` use the current working directory and the temporary directory respectively.

Power tools in the DSL include `revolve` for hollow turned shapes (see [examples/vase.mm](examples/vase.mm)), `extrude` with concave polygons via ear clipping, and `bbox` for programmatic placement checks.

---

## Examples

Run any example with `millmesh run examples/<name>.mm --out out`.

| Scene | What it demonstrates | Volume (mm³) | Triangles | Watertight | Files |
|---|---|---:|---:|:---:|---|
| [bracket.mm](examples/bracket.mm) | Plate + upright, `.union`, two holes, horizontal slot, triple export | 5265.239 | 2372 | yes | binary STL, ASCII STL, OBJ |
| [phone_stand.mm](examples/phone_stand.mm) | `wedge` dock, backrest, lip, rotated cable hole | 50866.405 | 756 | yes | binary STL, OBJ |
| [vase.mm](examples/vase.mm) | 64-segment `revolve` of a 20-point hollow profile | 29401.817 | 2176 | yes | binary STL, OBJ |
| [dice.mm](examples/dice.mm) | 20 mm d6 with 21 faceted pip cutters on six faces | 7829.662 | 4824 | yes | binary STL, OBJ |

These numbers are measured from the release binary and asserted in the integration tests (`tests/cli.rs` runs all four examples, re-imports every STL with `millmesh info`, and checks watertightness, triangle counts, volumes and file structure).

The die deliberately uses `sphere(2.3, 4)` — a square bipyramid with 8 triangles — for its pips instead of a 100-triangle UV sphere. Twenty-one sequential BSP cuts with rounder spheres take minutes and thousands of faces; the faceted cutters finish in ~0.7 s and give a crisp low-poly look. This is the honest BSP trade-off: great for modest primitive-vs-primitive CSG, not a replacement for a production mesh-boolean library.

---

## CLI

```
millmesh 0.1.0 — sub-2 MB pure-Rust headless parametric 3D modeling for agents

USAGE:
  millmesh run <scene.mm> [--out <dir>]   Run a DSL scene and export its files
  millmesh eval "<expr>" [--out <dir>]    Evaluate DSL code and print the result
  millmesh info <model.stl>               Print STL metrics as JSON
  millmesh repl [--out <dir>]             Interactive DSL shell
  millmesh mcp                            Start the stdio MCP server (JSON-RPC)
  millmesh --help | --version
```

| Command | Behavior |
|---|---|
| `run scene.mm --out dir` | Reads and evaluates the scene. Prints the output of every `print(...)`, then one `exported <path> (<format>, <bytes> bytes)` line per file. Creates `dir` if needed. Exits 1 with a line/column error on failure. |
| `eval "expr"` | Evaluates DSL code (one expression or a program). Prints `print(...)` lines, then the final value: scalars/strings/lists as text, a mesh as pretty metrics JSON, `nil` prints nothing. `--out` sets the export directory. |
| `info model.stl` | Auto-detects binary or ASCII STL, recomputes normals, and prints pretty JSON: `file`, `format`, `bytes`, `volume`, `surface_area`, `triangles`, `vertices`, `watertight`, `bounding_box.{min,max,size}`. |
| `repl [--out dir]` | Line-oriented REPL. Variables persist; multi-line input works while parentheses/brackets are open. Commands: `:help`, `:vars`, `:out [dir]`, `:reset`, `:quit`. When stdin is piped, prompts/banner are suppressed so it scripts cleanly. |
| `mcp` | Starts the MCP server on stdin/stdout. Nothing else is written to stdout; protocol errors go through JSON-RPC. |

Example `info` output (run on `out/bracket.stl`; binary STL stores coordinates as `f32`, so the imported volume differs from the scene's `f64` print in the fourth decimal):

```json
{
  "file": "out\\bracket.stl",
  "format": "stl-binary",
  "bytes": 118684,
  "volume": 5265.239079042209,
  "surface_area": 3750.6632812808784,
  "triangles": 2372,
  "vertices": 1186,
  "watertight": true,
  "bounding_box": {
    "min": [0,0,0],
    "max": [40,30,18],
    "size": [40,30,18]
  }
}
```

---

## MCP server

`millmesh mcp` speaks JSON-RPC 2.0 over stdio. Messages are newline-delimited by default — the MCP stdio transport standard — and `Content-Length: N\r\n\r\n` framed messages (LSP-style) are also accepted; each response uses the framing of its request. Advertised protocol versions: `2025-06-18` (default), `2025-03-26`, `2024-11-05`.

Client configuration (Claude Desktop, Cursor, Cline or any MCP client):

```json
{
  "mcpServers": {
    "millmesh": {
      "command": "/absolute/path/to/millmesh",
      "args": ["mcp"]
    }
  }
}
```

On Windows use the absolute path to `millmesh.exe` and escape backslashes in JSON.

### Tools

| Tool | Arguments | Returns |
|---|---|---|
| `model_dsl` | `source` (string, required) — DSL program executed in an isolated temporary directory | `structuredContent` with `prints`, `files` (each: `name`, `format`, `bytes`, `metrics`), top-level `metrics` for the last exported mesh (or final mesh expression; `null` if none), and `value`. The temp directory is deleted afterwards. |
| `export_stl` | `source` (string, required), `format` (`"binary"` default or `"ascii"`), optional `save_path` | `format`, `bytes`, `encoding` (`base64` or `utf8`), `data` (base64 binary STL or raw ASCII STL text), `metrics`, optional `saved_to`, optional `prints`. The mesh is the last mesh-valued expression or the mesh passed to `export`. |
| `mesh_info` | one of `source` (DSL), `stl_base64` (base64 STL), or `path` (STL file on the server) | `format` (`dsl`, `stl-binary` or `stl-ascii`), `metrics`, plus `bytes`/`path` when applicable. |
| `csg` | `operation` (`union`｜`difference`｜`intersection`), `a`, `b` (DSL expressions each producing a mesh) | `operation` and `metrics` of the resulting solid. |

Every successful tool call returns MCP `content` (one text block containing pretty JSON), `structuredContent` (the same JSON value), and `isError: false`. Tool-level failures return `isError: true` with an `Error: ...` text block; JSON-RPC-level problems (unknown method, unknown tool, malformed params) return standard error objects with codes `-32700`, `-32600`, `-32601`, `-32602`. Notifications receive no response.

Minimal session (one JSON object per line):

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"agent","version":"1.0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"model_dsl","arguments":{"source":"m = box(10, 10, 10).sub(box(4, 4, 20).translate(3, 3, -5)); export(m, \"part.stl\"); print(volume(m));"}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"csg","arguments":{"operation":"difference","a":"box(10, 10, 10)","b":"box(4, 4, 20).translate(3, 3, -5)"}}}
```

The `model_dsl` call returns a file list like `[{"name":"part.stl","format":"stl-binary","bytes":<84+50*triangles>,"metrics":{...}}]` and top-level metrics with `volume: 840`, `watertight: true`. The `mesh_info` tool accepts **exactly one** of `source`, `stl_base64`, or `path`, so agents can measure DSL expressions, STL bytes, or STL files they just exported; passing zero or multiple sources returns a clean `isError: true` tool error.

---

## Architecture

```
src/
  mesh.rs        indexed triangle mesh, transforms, normals, metrics, watertight check
  primitives.rs  box, sphere, cylinder, cone, torus, wedge, extrude/prism, revolve
  csg.rs         BSP-tree union/difference/intersection, welding, T-junction repair
  io.rs          binary/ASCII STL export + import, OBJ export
  json.rs        dependency-free JSON parser/serializer (used by CLI + MCP)
  dsl.rs         lexer, recursive-descent parser, AST, evaluator, export sandbox
  mcp.rs         stdio JSON-RPC/MCP transport, tools, base64
  main.rs        CLI: run, eval, info, repl, mcp
  lib.rs         library exports
tests/
  cli.rs         real-binary CLI, example, REPL and info tests
  docs.rs        runs every mm block in README, DSL_GUIDE and SHOWCASE against the binary
  mcp_stdio.rs   real-binary MCP framing/session tests
examples/        bracket.mm, phone_stand.mm, vase.mm, dice.mm
```

**Data model.** `Mesh { vertices: Vec<[f64;3]>, faces: Vec<[u32;3]> }` is indexed with shared vertices. Faces are counter-clockwise viewed from outside, so closed solids have positive signed volume. Normals are never stored: face normals (`face_normals`) and area-weighted smooth vertex normals (`vertex_normals`) are computed from geometry, so transforms and CSG cannot leave stale normals behind. Exporters recompute normals per facet.

**CSG choice: BSP trees, not voxels.** Each solid is converted to triangles, then polygons are split against BSP planes with a `1e-6` model-unit on-plane tolerance. Boundary pieces are recombined using the classic union/difference/intersection algorithm. Before triangulation, vertices are welded with a 27-neighbour spatial hash at `2e-6`, and any triangle edge that fails to pair with an opposite edge is split at vertices lying on it (T-junction repair, `5e-6` projection tolerance, up to 32 passes).

Why BSP:
- Faces stay flat — a 40 mm plate does not pick up staircase artifacts, and there is no resolution parameter to tune.
- Volumes and areas track analytic values up to the primitives' own polygonal approximation. A 10×10×10 box minus a centred 64-sided radius-3 cylinder measures exactly `1000 - 0.5*64*9*sin(2π/64)*10` in tests, and is watertight.
- Output is a compact indexed triangle mesh directly usable by STL/OBJ and chained CSG.

Trade-offs, stated plainly:
- **Fragmentation:** each cutter's planes split polygons across the mesh, so many sequential curved cuts grow face counts quickly. Twenty-one round-sphere pips were too slow; the die example uses 8-triangle faceted pips and finishes in well under a second.
- **Coplanar and tangent surfaces:** handled for the tested primitive cuts (plate with holes, welding of coplanar box unions, disjoint intersections, identical-solid difference), but tolerance-based BSP is not a formal exact-arithmetic method. Near-tangent geometry or adversarial meshes can leave slivers or unmatched edges — `watertight` reports the truth rather than hiding it.
- **Recursion and scale:** BSP nodes recurse; large or adversarial meshes can be slow or hit stack limits. Coordinates are assumed to be in millimetre-like ranges because tolerances are absolute.
- **Closed-solid assumption:** CSG rejects empty meshes, missing vertices, non-finite coordinates, zero-area faces, meshes with fewer than four triangles and zero-volume inputs. Meshes should be closed, consistently oriented solids; open meshes are not valid solids. The intersection of disjoint solids is returned as an empty mesh.

**Watertightness.** `is_watertight()` canonicalizes vertices with a spatial hash at `2e-6` Euclidean tolerance (robust to grid-boundary rounding), rejects degenerate/zero-area faces and repeated indices, and requires every directed edge to occur exactly once with exactly one opposite edge. All primitives, every STL round-trip in tests, all four example exports and the tested CSG solids pass this check. STL itself carries no topology, so it cannot preserve a proof — only the triangles.

**Not in v0.1:** fillets, chamfers, shells, lofts/sweeps, text, B-rep/STEP, 3MF/glTF, OBJ/ASCII-STL import outside the auto-detecting STL reader, rendering/previews, WASM build, loops or user-defined functions in the DSL, and blend operations. Some of these appear in [Roadmap](#roadmap).

---

## Benchmarks

Measured on **2026-12-25** with the release profile (`opt-level = "z"`, LTO, one codegen unit, strip, `panic = "abort"`), Rust 1.100.1, Windows 11 x86_64 MSVC, Intel Core i5-10400F @ 2.90 GHz. Each timing is the median of 7 runs after one warm-up, wall-clock including process startup; output is suppressed. Single-threaded throughout.

| Operation | Median | Notes |
|---|---:|---|
| `millmesh eval "volume(box(10, 20, 30))"` | 6.4 ms | process start, parse, eval, print |
| `millmesh eval` box minus 32-seg cylinder | 13.0 ms | CSG + volume |
| `millmesh run examples/bracket.mm --out out` | 105.4 ms | union + 3 cuts; 2,372 tris; 3 files (118,684 + 536,125 + 214,412 bytes) |
| `millmesh run examples/phone_stand.mm --out out` | 25.0 ms | 2 unions + 1 cut; 756 tris; 2 files |
| `millmesh run examples/vase.mm --out out` | 27.4 ms | 64-segment revolve; 2,176 tris; 2 files |
| `millmesh run examples/dice.mm --out out` | 712.2 ms | 21 faceted pip cuts; 4,824 tris; 2 files |
| `millmesh info out/bracket.stl` | 13.0 ms | parse 118,684-byte binary STL, weld, measure |
| **Release binary size** | **359,424 bytes (351 KiB)** | `target/release/millmesh.exe`; target is under 2 MB |

These numbers are from one machine and will differ by platform and CPU; Linux/macOS binary sizes and timings are not measured here. The performance-test bar for changes: keep the release binary under 2 MB, `cargo test` under a few seconds, and all examples watertight.

---

## Comparison vs Blender and sculta

This is a deliberately narrow comparison; see [docs/COMPARISON.md](docs/COMPARISON.md) for a fuller matrix and re-check third-party facts before quoting them.

| | **millmesh 0.1.0** | **sculta** (Dec 2026 wave flagship) | **Headless Blender (`bpy`)** |
|---|---|---|---|
| What it is | Small pure-Rust mesh kernel + `.mm` DSL + CLI + MCP | Broad pure-Rust, agent-native 3D modeling engine (workspace, WASM + native) | Full 3D creation suite scripted in Python with `--background` |
| License | **MIT** | GPL-3.0-or-later | GPL-3.0-or-later |
| Install weight | **359,424-byte binary** measured on Windows x86_64; zero third-party crates | Pure Rust; its README in Dec 2026 reports ~2.96 MB WASM and ~5.7-7.2 MB native builds (per [docs/COMPARISON.md](docs/COMPARISON.md)) | Roughly 1 GB installed (varies by platform/version); hundreds of MB is the usual order of magnitude |
| Modeling surface | Primitives, extrude, revolve, transforms, BSP CSG, measurements, STL/OBJ export, STL import | ~20 formats, smooth/SDF booleans, fillets, shells, lofts, STEP export, built-in rendering, assertions, agent-oriented pipe language | Everything: modeling, modifiers, sculpting, rendering, simulation, import/export via add-ons |
| Agent interface | Built-in stdio MCP + CLI + REPL + embeddable Rust library | Built-in MCP + CLI + skills; WASM/native | DIY: agent writes `bpy` scripts and shells out |
| Best fit | Agents and scripts that need a tiny offline kernel for parametric parts and printable STL, with a permissive license | Agents that need a wider modeling/rendering/format feature set and can take GPL-3.0-or-later | Visual or heavy mesh workflows where install size and Python are acceptable |
| Not for | STEP/B-rep, fillets, rendering, heavy mesh booleans | Minimal-binary, MIT-licensed embedding | Small containers, offline-only tiny agents, MIT licensing |

millmesh does **not** claim to replace Blender, sculta, OpenSCAD, CadQuery or manifold3d. It offers a different point in the design space: a 351 KiB MIT-licensed kernel that an agent can run, measure and trust for modest parts.

| Feature | millmesh | sculta (wave flagship) | Headless Blender |
|---|:---:|:---:|:---:|
| Parametric primitives + transforms | ✅ | ✅ | ✅ |
| Extrude + revolve | ✅ | ✅ | ⚠️ via Python/modifiers |
| Union / difference / intersection | ✅ | ✅ (+ smooth blends) | ✅ |
| Measurements JSON + watertight flag | ✅ | ✅ | ⚠️ via Python |
| STL binary/ASCII export + import | ✅ | ✅ | ✅ |
| OBJ export / import | ✅ / ❌ | ✅ / ✅ | ✅ / ✅ |
| STEP / B-rep, fillets, rendering, 3MF/glTF | ❌ | ✅ | ✅ (STEP via add-ons) |
| Std-only tiny binary, MIT | ✅ | ❌ (workspace, GPL-3.0-or-later) | ❌ |
| Built-in MCP server | ✅ | ✅ | ❌ (DIY) |

---

## Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
cargo build --release
```

Current result (Rust 1.101.0, Windows 11):

- **62 library unit tests** — primitives counts/volumes/areas, watertightness, transforms, CSG volumes + watertight repair, STL binary/ASCII round-trips, OBJ structure, JSON parser/serializer, DSL lexer/parser/evaluator/errors/export sandbox/UTF-8 BOM handling, MCP base64, protocol dispatch, tool calls, `mesh_info` exactly-one-source enforcement, and in-process framing.
- **3 binary unit tests** — the REPL continuation check (`bracket_depth` in `src/main.rs`): plain `()`/`[]` nesting, brackets inside string literals (including escaped quotes and backslashes), and brackets inside `#`/`//` and nested `/* ... */` comments.
- **6 CLI integration tests** — real binary: `eval`, `run` on all four examples, `info` on binary and ASCII STL, REPL persistence/exports/reset, UTF-8 BOM scene files, help/version/error paths.
- **5 docs regression tests** — execute all seven `mm` blocks in `docs/DSL_GUIDE.md`, all five `docs/SHOWCASE.md` scenes and both `README.md` scenes verbatim through `millmesh run`; verify SHOWCASE metrics against the printed tables and re-import every exported STL; guard against stale placement/tolerance text, NUL bytes and `mesh_info` tool-name typos; check that every internal markdown anchor link resolves to its GitHub-style heading slug.
- **3 MCP stdio integration tests** — real binary session with newline-delimited framing (initialize, notification, tools/list, all four tools, ping), a `Content-Length` framed exchange, and `mesh_info` multiple-source rejection plus BOM-prefixed DSL input.
- **14 edge-case integration tests** across four files — `tests/dsl_lexer_edge_cases.rs` (2: string-escape error paths, malformed comments and out-of-range numbers), `tests/json_accessor_edges.rs` (3: mismatched-type accessors, escaped strings and surrogate pairs, compact scalar arrays), `tests/json_number_parse_edges.rs` (3: malformed number/structure errors, whitespace only between tokens, number formatting), `tests/stl_edge_cases.rs` (6: ASCII STL error reasons, case-insensitive keywords, empty solid, NaN vertex rejection, zero-area facets, OBJ header counts for an empty mesh).
- Total: **93 tests passing** in about 8 seconds of test execution.

Selected guarantees enforced by tests:
- `box(3,4,5)`: 8 vertices, 12 triangles, volume 60, area 94, watertight.
- A `.mm` file, `eval` expression, or MCP source beginning with a UTF-8 BOM (`U+FEFF`) is accepted and runs normally.
- `mesh_info` accepts exactly one of `source`, `stl_base64`, or `path`; zero sources or any combination of two/three returns `isError: true` with a message stating that exactly one is required (explicit `null` values count as absent).
- Sphere/cylinder/cone/torus volumes and areas match analytic values within their polygon budget; a 32-segment sphere is within 2%.
- Box minus a centred 64-sided cylinder: volume matches the polygonal value to 0.01, within 0.6 of `1000 - 90π`, watertight.
- Extrude handles clockwise input, collinear points and concave polygons (L-shape area/volume exact); rejects bow-ties and zero area.
- Binary STL round-trip of a box and a 32-segment sphere preserves triangle count, vertices-before/after, watertightness and volume.
- `export`/`import` paths containing `..`, drive letters, colons or absolute roots are rejected.
- MCP framing test covers interleaved line-framed and `Content-Length`-framed requests, notifications producing no output, and `-32700` on malformed JSON.

---

## Roadmap

Plans for v0.2+, in rough priority order. Nothing here is shipped until it has tests.

- [ ] **CSG performance:** balanced splitting-plane selection, spatial indexing for T-junction repair, and polygon merging to cut face counts on multi-cutter parts.
- [ ] **More robust booleans:** fuzz coplanar/tangent/near-degenerate cases; add regression scenes; explore a hybrid path for many-cutter shapes.
- [ ] **DSL ergonomics:** `let`-style local scopes, `for`/array helpers, comparisons and conditionals, user-defined functions, optional unit suffixes.
- [ ] **Formats:** OBJ import, 3MF export, colored/multi-object STL/OBJ, optional ASCII STL import refinements.
- [ ] **Geometry:** capsule, tube, helix/spring, chamfer/fillet on convex edges, shell/hollow offset for simple solids, mesh repair helpers.
- [ ] **MCP:** resource links for saved files, progress notifications, an optional HTTP transport experiment, richer JSON Schema/output schemas.
- [ ] **Platforms:** WASM build, Linux/macOS binary size measurements in CI, reproducible release artifacts.
- [ ] **Verification:** property-based tests against analytic formulas, STL round-trip fuzzing, slicer smoke checks.

Have a use case that needs something else? Open an issue — see [CONTRIBUTING.md](CONTRIBUTING.md).

---

## Documentation

- [docs/DSL_GUIDE.md](docs/DSL_GUIDE.md) — tutorial-style walkthrough of the `.mm` language.
- [docs/COMPARISON.md](docs/COMPARISON.md) — detailed comparison with alternatives.
- [docs/FAQ.md](docs/FAQ.md) — robustness, tolerances, use cases.
- [docs/SHOWCASE.md](docs/SHOWCASE.md), [docs/DEMO_SCRIPT.md](docs/DEMO_SCRIPT.md), [docs/PITCH.md](docs/PITCH.md) — walkthroughs and demo material.
- [extras/README.md](extras/README.md), [extras/prompt-pack.md](extras/prompt-pack.md), [extras/print-tolerances.md](extras/print-tolerances.md), [extras/glossary.md](extras/glossary.md) — agent prompts, printing notes, glossary.
- [launch/LAUNCH.md](launch/LAUNCH.md) — launch posts (Show HN, X, Reddit).
- [CHANGELOG.md](CHANGELOG.md), [SECURITY.md](SECURITY.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [CONTRIBUTING.md](CONTRIBUTING.md).

This README, the source code and the tests are canonical. The deep-dive guides in `docs/` (`DSL_GUIDE.md`, `SHOWCASE.md`, `FAQ.md`, `DEMO_SCRIPT.md`) are aligned with and regression-checked against the shipped 0.1.0 binary; if anything ever disagrees, the README, code and `cargo test` win (and a PR to fix the doc is welcome).

---

## Related

- **[binlens-mcp](https://github.com/k1yr5/binlens-mcp)** — MCP tooling from the same crew for inspecting binaries and build artifacts; pair it with millmesh when your agent goes from model file to shipped STL.
- **[reelforge](https://github.com/k1yr5/reelforge)** — code-first media generation from the same crew; use it alongside millmesh when a design needs a demo reel or launch clip.

---

## Star CTA

If millmesh saves your agent from a 400 MB install, or gives you a clean tiny kernel to embed, **star the repo** and tell one person building with agents. Stars help more Rust and agent-tooling folks find a small, honest CAD kernel. Issues, counterexamples to our CSG claims, and benchmark runs on other platforms are especially welcome.

MIT licensed. Built with zero dependencies and a lot of respect for `std`.

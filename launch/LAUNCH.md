# millmesh launch kit

Everything below is ready to post or adapt. All numbers come from the measured release build on Windows 11 x86_64 MSVC with Rust 1.100.1 (see the README Benchmarks table). Be transparent that millmesh is v0.1.0, mesh-only, and uses BSP-tree CSG. Never ask for upvotes or coordinate voting.

## 5 title hooks

1. **Blender is 400 MB. Your agent needs 1 MB.** — primary tagline for README, X and banners.
2. **Show HN: millmesh – a 351 KiB pure-Rust 3D modeling engine for AI agents**
3. **I built a 351 KiB CAD kernel because my agent kept wanting Blender**
4. **Zero crates, 93 tests, one binary: parametric 3D modeling for agents**
5. **The sculta wave made agents want CAD. Here is a 351 KiB MIT kernel for them**

Alternates:

- **From `.mm` to watertight STL in 6 ms — a tiny Rust kernel with MCP built in**
- **Your local model can't click Blender. Give it a 351 KiB MCP server instead.**

---

## Show HN

**Title:** Show HN: millmesh – a 351 KiB pure-Rust 3D modeling engine for AI agents

**URL:** https://github.com/k1yr5/millmesh

**Text (optional first comment):**

Hi HN — I built millmesh, a headless parametric 3D modeling engine in pure Rust with zero third-party crates. The release binary is 359,424 bytes (351 KiB) on Windows x86_64 MSVC, and it does primitives, transforms, CSG booleans, measurements, STL/OBJ export, STL import, a small `.mm` language, a CLI, a REPL and a stdio MCP server.

I kept running into the same gap with coding agents: they can write OpenSCAD or `bpy`, but then you need a multi-hundred-MB install, a Python environment, or a GUI-class stack just to produce and check a bracket. The sculta wave this month (~37k stars, ~+9.3k/month) showed agents want code-first, pure-Rust 3D. millmesh is my attempt at the smallest honest kernel for that job, under MIT.

What's inside:

- **Primitives:** box, sphere, cylinder, cone, torus, wedge, extrude (concave polygons OK), revolve.
- **CSG:** union, difference, intersection via BSP trees — no voxel grid or resolution knob. Vertices are welded with a spatial hash and T-junctions are repaired; a 10×10×10 box minus a centred 64-sided cylinder matches the polygonal volume formula to 0.01 and passes the watertight check.
- **DSL:** a hand-written lexer + recursive-descent parser. Variables, arithmetic, method chains, comments, strings and lists, line/column errors. Example:

  ```mm
  bracket = box(40, 30, 4)
      .sub(cylinder(3, 10).translate(10, 10, 0))
      .sub(cylinder(3, 10).translate(30, 10, 0));
  export(bracket, "bracket.stl");
  print(volume(bracket));
  ```

- **CLI + MCP:** `run`, `eval`, `info`, `repl`, `mcp`. MCP tools: `model_dsl` (runs in an isolated temp dir, returns file list + metrics), `export_stl`, `mesh_info`, `csg`. Newline-delimited JSON-RPC; `Content-Length` framing works too.
- **Measured:** `eval "volume(box(10,20,30))"` → 6000 in 6.4 ms; `run examples/bracket.mm` → 105 ms, 2,372 triangles, watertight, 3 files; `run examples/dice.mm` → 712 ms for 21 pip cuts.

Honest limits: BSP CSG is great for modest primitive cuts and slow/fragile for dozens of round cutters (the die uses 8-triangle faceted pips so 21 cuts finish in under a second). No fillets, STEP/B-rep, rendering, 3MF or WASM in v0.1. It is not a Blender replacement; it is a tiny MIT kernel for agents that need parts and STL.

93 tests pass (`cargo test`, 62 lib unit + 3 binary unit + 6 CLI + 5 docs + 3 MCP stdio + 14 edge-case integration). The README has architecture, trade-offs, a real comparison with sculta/Blender, and a roadmap. I would love feedback on CSG counterexamples, weird STL files, and what agents actually need next.

---

## X thread

Replace the link with the final repo URL. Each post fits within 280 characters.

1. Blender is 400 MB. Your agent needs 1 MB.

Today I'm releasing millmesh: a 351 KiB pure-Rust 3D modeling engine for AI agents — zero third-party crates, MIT. Primitives, CSG, STL/OBJ, a `.mm` DSL, CLI + MCP. 🧵

2. Why now: the sculta wave (~37k stars, ~+9.3k/month in Dec 2026) proved agents want headless, pure-Rust 3D — not a GUI.

millmesh is the tiny, MIT-licensed kernel for that workflow: one binary, std only, built for tools and measurements.

3. The `.mm` DSL is small but real — variables, arithmetic, method chaining, comments, line/col errors:

bracket = box(40, 30, 4)
  .sub(cylinder(3, 10).translate(10, 10, 0))
  .sub(cylinder(3, 10).translate(30, 10, 0));
export(bracket, "bracket.stl");
print(volume(bracket));

4. CSG = BSP trees, not voxels. No resolution knob; faces stay flat.

Box minus a centred 64-sided cylinder hits the polygonal volume to 0.01 and passes the watertight check. Spatial-hash welding + T-junction repair included.

Trade-off: many curved cutters get slow. Stated plainly in the README.

5. One binary, four MCP tools over stdio JSON-RPC:

• model_dsl — run a script in an isolated temp dir, get files + metrics
• export_stl — base64 binary or raw ASCII STL
• mesh_info — measure DSL or STL bytes
• csg — union / difference / intersection

No Python. No browser. No network.

6. Measurements so agents can check their own work: volume, surface area, bbox, triangle/vertex counts, watertight.

`millmesh eval 'volume(box(10,20,30))'` → 6000 in ~6 ms.
`millmesh info out/bracket.stl` → metrics JSON from binary or ASCII STL in ~13 ms.

7. Measured release build: 359,424 bytes (351 KiB) on Windows 11 MSVC, Rust 1.100.1.

Examples (median of 7 runs):
• bracket — 105 ms, 2,372 tris, watertight
• phone stand — 25 ms, 756 tris
• vase — 27 ms, 2,176 tris
• dice — 712 ms, 4,824 tris

All four export watertight STL.

8. What it isn't: no STEP/B-rep, fillets, rendering, 3MF or WASM yet. It's a focused mesh kernel for modest parts.

Need ~20 formats + rendering? sculta is broader. Need MIT + 351 KiB + built-in MCP? Try millmesh.

9. 93 tests pass (62 lib unit, 3 binary unit, 6 CLI, 5 docs, 3 MCP stdio, 14 edge-case integration). clippy -D warnings and fmt are green.

Code + benchmarks + roadmap: https://github.com/k1yr5/millmesh

If your agent designs physical things, give it a small kernel. Feedback and CSG counterexamples welcome ⭐

---

## Reddit — r/rust

**Title:** millmesh: a 351 KiB std-only Rust 3D modeling kernel with a DSL, BSP CSG, STL/OBJ, CLI and MCP

**Body:**

Hi r/rust — I've been building **millmesh**, a pure-Rust, zero-dependency headless 3D modeling engine aimed at AI-agent workflows. v0.1.0 is ready for feedback.

**What it does**

- Indexed triangle meshes (`Vec<[f64;3]>` + `Vec<[u32;3]>`), normals computed on demand.
- Primitives: `box`, `sphere`, `cylinder`, `cone`, `torus`, `wedge`, `extrude`/`prism` (ear clipping for concave polygons), `revolve` (turned forms like vases).
- Transforms: translate, rotate (degrees, X→Y→Z), uniform/per-axis scale, mirror by axis or normal. Negative determinant flips winding.
- CSG: union / difference / intersection via BSP trees. No voxel grid, no resolution parameter.
- Measurements: signed-tetra volume, surface area, bbox, triangle/vertex counts, manifold watertight check.
- I/O: binary STL, ASCII STL and OBJ export; binary + ASCII STL import.
- `.mm` DSL: hand-written lexer + recursive-descent parser + tree-walking evaluator. Variables, arithmetic, function calls, method chaining, comments, strings/booleans/lists, line/col errors, sandboxed export/import paths.
- CLI: `run`, `eval`, `info`, `repl`, `mcp`.
- MCP server: stdio JSON-RPC 2.0, newline-delimited (plus optional `Content-Length` framing). Tools: `model_dsl`, `export_stl`, `mesh_info`, `csg`.

**Why std-only**

The release binary is **359,424 bytes (351 KiB)** on Windows 11 x86_64 MSVC with Rust 1.100.1 (`opt-level = "z"`, LTO, one codegen unit, strip, panic abort). JSON parsing, base64, STL parsing and the language are all in-repo. Cargo.toml has an empty `[dependencies]` section. The target is sub-2 MB; we're at 0.34 MiB on this platform. Linux/macOS sizes are not measured yet.

**CSG details (the part I'd most like reviewed)**

Polygons are split against BSP planes with a 1e-6 tolerance. After boolean evaluation, vertices are welded via a 27-neighbour spatial hash at 2e-6, then any unmatched triangle edge is split at vertices lying on it (T-junction repair). That last step was essential for making outputs like "box minus cylinder" pass our edge-pairing watertight check.

Tests cover box/sphere/cylinder/cone/torus volumes vs analytic values, a box minus 64-sided cylinder (matches the polygonal formula to 0.01, within 0.6 of `1000 - 90π`, watertight), disjoint intersections, identical-solid difference, and chained CSG.

**Honest limits**

- BSP splits polygons along infinite planes, so many sequential curved cutters fragment the mesh quickly. Twenty-one round-sphere dimples were too slow; the dice example uses 8-triangle bipyramid pips and runs in ~0.7 s.
- It is a mesh kernel for modest parts: no fillets, shells, lofts, STEP/B-rep, rendering or 3MF.
- Coplanar/tangent cases are tolerance-based, not exact arithmetic. If watertight repair can't pair an edge, `watertight` reports `false`; it does not fudge the check.
- BSP recursion and absolute tolerances mean adversarial/large meshes or non-millimetre scales need care.

**Examples and tests**

- `examples/bracket.mm` — plate + upright + holes + slot; 2,372 triangles, watertight; ~105 ms median.
- `examples/phone_stand.mm` — wedge + backrest + lip + cable hole; 756 triangles; ~25 ms.
- `examples/vase.mm` — 64-segment revolve of a hollow profile; 2,176 triangles; ~27 ms.
- `examples/dice.mm` — 21 faceted pip cuts; 4,824 triangles; ~712 ms.
- 93 tests pass: 62 lib unit, 3 binary unit (REPL bracket depth), 6 real-binary CLI, 5 docs regression, 3 real-binary MCP stdio (including Content-Length framing), 14 edge-case integration (DSL lexer escapes, JSON accessors and number parsing, STL error paths). `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass.

Repo: https://github.com/k1yr5/millmesh — README has the architecture, benchmark table (with the exact machine and run count), a sculta/Blender comparison, and the roadmap.

I'd especially value: (1) CSG/watertight counterexamples, (2) thoughts on BSP vs a small exact-predicate or manifold approach while staying std-only, (3) API/DSL naming feedback before 0.2. Thanks!

---

## Reddit — r/3Dprinting

**Title:** I gave my AI agent a 351 KiB offline CAD tool instead of Blender — bracket, phone stand, vase and dice STL examples inside

**Body:**

I make parts by describing dimensions and letting an agent do the CAD grunt work. The usual options were heavier than I wanted (Blender + Python, or a full OpenSCAD/CadQuery setup), so I built **millmesh**: a single 351 KiB binary that reads plain-text `.mm` files and writes binary STL, ASCII STL and OBJ. Millimetres, Z up, no Python, no browser, fully offline.

**The four examples all ran and exported watertight STLs**

| Part | Source | Volume (mm³) | Triangles | Watertight | Release time |
|---|---|---:|---:|:---:|---:|
| L-bracket (plate + upright, two 6 mm holes, lightening slot) | `examples/bracket.mm` | 5265.24 | 2,372 | yes | 105 ms |
| Phone stand (wedge dock, backrest, front lip, cable hole) | `examples/phone_stand.mm` | 50,866.41 | 756 | yes | 25 ms |
| Hollow vase (revolved profile, 3.2 mm walls, flared lip) | `examples/vase.mm` | 29,401.82 | 2,176 | yes | 27 ms |
| 20 mm d6 dice (real 1–6 pips on all six faces) | `examples/dice.mm` | 7829.66 | 4,824 | yes | 712 ms |

"Watertight" here means millmesh's own manifold check passes: every triangle edge pairs with exactly one opposite edge, no degenerate triangles. It is not a guarantee against every slicer quirk, so please still run the STL through your own slicer and check the preview.

**What the modeling looks like**

```mm
bracket = box(40, 30, 4)
    .sub(cylinder(3, 10).translate(10, 10, 0))
    .sub(cylinder(3, 10).translate(30, 10, 0));
export(bracket, "bracket.stl");
print(volume(bracket));
```

`box(40, 30, 4)` sits on the XY plate from (0,0) to (40,30), 4 mm tall. The cylinders are 6 mm holes. The repo example adds an upright with a slot and exports binary STL, ASCII STL and OBJ.

**Printing notes**

- Units are millimetres by convention. `box`, `cylinder`, `cone`, `wedge` and `extrude` start at the origin and grow into +X/+Y/+Z; `sphere` and `torus` are centred on the origin; `revolve` follows its profile.
- No automatic supports, orientation advice, or slicer profiles — it is a geometry kernel, not a slicer.
- Dimensions and seam allowances are yours to design; this is not a fit-guaranteed phone stand or dice tolerance study. Check clearances against your printer.
- The die uses faceted pips (square dimples) so 21 boolean cuts finish in under a second. That's a deliberate speed trade-off; rounder pips are possible but slow with the current BSP CSG.

**Try it**

Repo + README with all four `.mm` sources: https://github.com/k1yr5/millmesh

```bash
cargo build --release
millmesh run examples/bracket.mm --out out
millmesh info out/bracket.stl
```

If you print one of these, I'd love to see a photo and hear what failed. Also tell me which printable primitive or feature (hex holes? snap-fit? fillets? text?) would actually help your workflow — roadmap input is welcome. (Disclosure: I'm the author.)

---

## Reddit — r/LocalLLaMA

**Title:** millmesh: a 351 KiB local MCP server that lets models generate, measure and export printable STL parts

**Body:**

I built a small local tool for models that can use MCP. It's called **millmesh**: a single Rust binary (359,424 bytes / 351 KiB on Windows x64), zero third-party crates, no network calls, no telemetry, no Python or browser. It gives a model a real headless 3D modeling surface for simple parametric parts.

**Why a separate geometry tool?**

Asking a model to write Blender Python or OpenSCAD works until the environment doesn't have a gigabyte-scale install, or until the model can't check its own geometry. millmesh exposes the operations directly over MCP and returns measurements, so the loop is: model → build → measure → export.

**MCP tools**

- **`model_dsl`** — runs a `.mm` program in an isolated temporary directory. Supports `export(model, "part.stl")`, ASCII STL and OBJ. Returns `files` (name, format, bytes, per-file metrics) and top-level `metrics` (volume, surface_area, triangles, vertices, watertight, bounding box), plus `prints`.
- **`export_stl`** — evaluates DSL and returns STL data: base64 for binary (default) or raw text for ASCII, with metrics and optional `save_path`. No need to parse files off disk.
- **`mesh_info`** — measures a DSL expression, base64 STL bytes, or an STL file path. Useful for checking a model's output or validating a round-trip.
- **`csg`** — union / difference / intersection of two DSL expressions producing meshes, returned with resulting metrics.

Transport is stdio JSON-RPC 2.0: newline-delimited by default (standard MCP stdio), and `Content-Length` framing also works. Advertised protocol versions: 2025-06-18, 2025-03-26, 2024-11-05. Notifications get no response; tool errors come back as `isError: true`; protocol errors use standard JSON-RPC codes.

**Client config**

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

(On Windows point at `millmesh.exe`. Any MCP host that launches stdio servers should work; I've tested the server directly with real-binary sessions, not against every host or model.)

**Example call**

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"model_dsl","arguments":{"source":"m = box(10, 10, 10).sub(box(4, 4, 20).translate(3, 3, -5)); export(m, \"part.stl\"); print(volume(m));"}}}
```

That returns a file entry for `part.stl` with `watertight: true` and top-level `volume: 840`.

**Safety properties that matter for local agents**

- DSL exports are sandboxed to the host-chosen output dir: absolute paths, drive prefixes, colons and `..` are rejected. Imports are likewise confined to the scene dir; MCP DSL runs use a fresh temp dir that is deleted afterwards.
- Stdout is protocol-only. No shell execution, no network, no third-party crates, no unsafe code.
- `mesh_info` with `path` can read an STL file on the server machine by design; if a host needs stricter confinement, omit file paths in your tool policy.

**Limits, honestly**

This is a v0.1 mesh kernel, not a full CAD system: primitives, extrude/revolve, transforms, BSP CSG, measurements, STL/OBJ export, STL import. No STEP, fillets, rendering, or 3MF. BSP CSG handles modest parts well (see the bracket in ~105 ms) but gets slow and face-heavy with many curved cutters. `watertight` is millmesh's edge-pairing check, not a slicer guarantee.

**Measured**

- Release binary: 359,424 bytes (Windows 11 x64 MSVC, Rust 1.100.1).
- `eval "volume(box(10,20,30))"`: 6.4 ms median.
- Four example scenes: bracket 105 ms, phone stand 25 ms, vase 27 ms, dice 712 ms; all export watertight STL.
- 93 tests including real-binary MCP stdio sessions, docs regression checks and BOM handling.

Repo + README + raw tool examples: https://github.com/k1yr5/millmesh

If you try it with a local model or MCP host, I'd like to hear: which model/host, whether the tool schemas were clear enough for it to call correctly, and what tool or DSL feature it kept wanting. (Disclosure: I'm the author.)

---

## Posting checklist

- [ ] Confirm every post links to `https://github.com/k1yr5/millmesh`.
- [ ] Re-run `cargo test`, `cargo build --release`, and record the binary size on the machine you quote; update numbers if they changed.
- [ ] Check `examples/` one more time with the release binary (`run` all four, `info` each STL).
- [ ] Post Show HN first (weekday morning US time tends to work); add the technical first comment immediately.
- [ ] Space out Reddit posts by at least a day; tailor the title to each community and disclose authorship.
- [ ] Post the X thread with a screenshot or short capture of `run examples/bracket.mm --out out` if possible (the README assets directory has banner/logo SVGs).
- [ ] Never ask for upvotes, never use alt accounts, and answer critical comments about CSG limits with data or a reproducible test case.
- [ ] Pin an issue for "CSG counterexamples" and one for "what should v0.2 include?" so feedback has a home.

# millmesh FAQ

Twelve real questions, answered plainly. If an answer says "not in v0.1", it
means not in v0.1 — check the repository before assuming it landed later.

*Last reviewed: 2026-12-25 (aligned with millmesh 0.1.0, Windows x86_64 release
binary 359,424 bytes).*

---

## 1. Is millmesh a B-rep kernel or a mesh kernel?

**A mesh kernel.** millmesh works on indexed triangle meshes: a list of `f64`
vertices and a list of triangles whose winding is counter-clockwise when seen
from outside the solid. Everything else follows from that:

- Primitives are tessellated. A cylinder with `64` segments is a 64-sided
  prism; a sphere is a UV sphere. There are no NURBS surfaces, no analytic
  curves, no topology of faces and edges, and no STEP export/import.
- Booleans (`union`, `difference`, `intersection`) cut triangle meshes against
  each other with BSP trees and return triangle meshes.
- Volumes, surface areas, bounding boxes, and the watertight flag are computed
  from those triangles.

**What this means in practice.** For 3D-printed brackets, stands, dice, vases,
and enclosures, triangle meshes are exactly what the slicer consumes anyway.
You do not need B-rep to ship an STL. If you need STEP files, fillets, shells,
or face-level CAD editing, use a B-rep tool such as CadQuery (OCCT) or sculta's
analytic STEP export path. See [COMPARISON.md](COMPARISON.md).

---

## 2. How precise is it? Is the output really watertight?

**Precision.** Geometry is computed in IEEE-754 double precision (`f64`),
including transforms and CSG. Two limits matter more than `f64`:

1. **Curved shapes are approximations.** A regular `n`-segment cylinder of
   radius `r` has cross-section area `(n/2)·r²·sin(2π/n)`. With `n = 64` that
   is about **99.84%** of the analytic circle area; with `n = 32`, about
   99.36%; with `n = 16`, about 97.5%. Choose segment counts for your
   tolerance; the DSL guide suggests sensible defaults (24 for sphere/cylinder/
   cone, 32 × 16 for torus, 32 for revolve).
2. **CSG works on a tolerance.** The BSP boolean treats vertices within `1e-6`
   model units of a plane as lying on it. Output vertices are welded with a
   27-neighbour spatial hash at `2e-6` Euclidean distance (so points that
   straddle an integer-grid boundary still merge). Unmatched triangle edges are
   then repaired as T-junctions: a vertex lying within `5e-6` of an edge
   interior splits that edge, for up to 32 passes. Coordinates should look like
   millimetre-scale numbers (roughly `0.1` to `1000`), not micrometres
   (`0.001`) or kilometres (`1000000`).

**Watertightness.** `watertight: true` comes from a real topological check, not
from wishful thinking:

- Vertices are canonicalized with a spatial hash using a `2e-6` Euclidean
  tolerance (the same scale as CSG welding), robust to grid-boundary rounding.
- Every directed triangle edge must occur exactly once and must have exactly
  one opposite directed edge.
- Degenerate or zero-area triangles, out-of-range indices, repeated vertex
  indices, and meshes with fewer than four triangles fail the check.

For a closed solid you also get a positive signed volume. On export, normals
are recomputed from the triangle winding rather than stored.

Caveats worth knowing:

- **Watertight is not the same as printable.** The check does not look for
  self-intersections, zero-thickness walls, or floating shells inside one
  another. Inspect the exported STL in a slicer or mesh viewer before printing
  anything expensive.
- **STL is single precision.** Binary STL stores coordinates as `f32`, and the
  ASCII writer prints scientific notation with six fractional digits. The
  kernel's `f64` precision is rounded on export. Don't design features at
  micron scale and expect STL to preserve them. Small volume differences
  between a scene's printed `f64` volume and `millmesh info` on its binary STL
  (typically in the fourth decimal) are expected.
- **Imported STL is welded** on a `1e-6` grid and re-indexed; an STL that was
  not watertight on disk will not become watertight just because it was
  imported. Zero-area facets are skipped on import.

Always read the metrics after a build; never assume `watertight` is `true`.

---

## 3. How robust is CSG?

**Good for everyday agent parts; not a certified solid modeler.** millmesh uses
BSP-tree booleans (the classic csg.js algorithm, reimplemented in Rust with
`f64`), with `union`, `difference`, and `intersection`.

Where it shines:

- Splitting polygons along exact intersection planes keeps flat faces flat — a
  40 mm plate stays a 40 mm plate, with no voxel grid and no staircase edges.
- Primitive-versus-primitive cuts whose operands overlap cleanly (pockets,
  holes, slots, windows, stepped bosses) are the well-trodden path. The test
  suite covers, among other cases:
  - a 10×10×10 box minus a centred 64-sided radius-3 cylinder (volume matches
    the polygonal formula to 0.01 and is watertight);
  - an overlapping-box union and intersection (volumes 1500/500, watertight);
  - chained CSG cuts and a spherical dimple;
  - disjoint union/difference/intersection, and an identical-solid difference
    returning an empty mesh.
- After booleans, vertices are welded with a 27-neighbour spatial hash at
  `2e-6`, and T-junctions are repaired by splitting unmatched edges at vertices
  that lie on them (projection tolerance `5e-6`, up to 32 passes). On the
  tested primitive cuts this yields watertight output rather than merely
  reporting T-junction failures.
- There is no resolution or grid parameter to tune.

Where it bites, stated honestly in `src/csg.rs`:

- **Coplanar and near-tangent surfaces.** Faces that lie exactly on the same
  plane, or cylinders tangent to a wall, can produce slivers, missing faces, or
  a `watertight: false` result. The `1e-6` plane tolerance decides these cases.
- **Fragmentation and speed.** BSP planes are infinite: every curved cutter
  splits polygons across the mesh, so many sequential curved cuts grow face
  counts quickly. Twenty-one cuts with 8-triangle faceted pips (the shipped dice
  example) finish in about half a second; 21 cuts with rounder 100-triangle
  spheres do not finish within 25 seconds on the reference machine and can take
  minutes. BSP is not a BVH-accelerated production boolean kernel.
- **Scale sensitivity.** Micrometre-scale coordinates or wildly mixed scales
  break tolerance assumptions. Model in millimetres.
- **Recursion depth.** BSP construction is recursive. Huge or adversarial
  meshes can exhaust the stack; agent-scale scenes of tens to a few hundred
  primitives are the intended regime.
- **T-junction repair is bounded.** It handles the unmatched-edge splits seen
  in normal primitive cuts. If a pathological mesh still has unpaired edges
  after 32 passes, `watertight` reports `false`; it never fudges the check.
- **Closed-solid inputs.** CSG rejects empty meshes, degenerate triangles,
  zero-volume sheets, non-finite coordinates, and meshes with fewer than four
  triangles. Results that are legitimately empty (disjoint intersection or
  subtracting a solid from itself) come back as empty meshes; passing an empty
  mesh into a further boolean is an error.

If you need maximum robustness on hard booleans, manifold3d, sculta, OCCT
(CadQuery), or Blender's exact solver are stronger. If a millmesh boolean fails,
see [question 11](#11-my-boolean-result-has-artifacts-or-watertight-false-what-now).

---

## 4. Why zero dependencies? Why no crates?

`Cargo.toml` has an empty `[dependencies]` section: millmesh is **std-only**,
on Rust 1.74+. No serde, no clap, no nalgebra, no external JSON, parser, or MCP
crate. `Cargo.lock` lists only `millmesh`.

Why:

- **Size.** The release profile is tuned for a sub-2 MB binary: `opt-level =
  "z"`, LTO, one codegen unit, `panic = "abort"`, stripped symbols. Every
  dependency is code you ship. The measured Windows x86_64 release binary is
  359,424 bytes (351 KiB).
- **Trust and auditability.** An agent that runs a CAD binary in its sandbox
  should not need to trust a 300-crate tree. The entire dependency surface is
  `std`, and the crate contains no `unsafe` code.
- **Build speed and offline builds.** `cargo build --release` works in
  air-gapped environments with no registry access, no vendoring, and no
  version-resolution drift.
- **Stability.** No upstream crate can break millmesh's build. The trade-off is
  that millmesh owns its JSON codec, base64 codec, `.mm` parser, CLI argument
  parsing, MCP stdio framing, and linear algebra — and those are smaller and
  less general than the crates you might otherwise pick.

"No crates" means no third-party crates. It does not mean no `std`, and it does
not stop *you* from depending on millmesh from a project that has other
dependencies.

---

## 5. How do I use millmesh from my agent over MCP?

millmesh ships a **Model Context Protocol** server that speaks JSON-RPC 2.0 over
stdio, so any MCP-capable host (Claude Desktop/Code, Codex, Cursor, OpenCode,
or your own client) can call the kernel as tools without shelling out.

**Start the server** (from the built binary; see the README for the current
invocation):

```bash
millmesh mcp
```

`millmesh mcp` writes **nothing at startup** — no banner, no "server ready"
line. Stdout is reserved for JSON-RPC responses; that silence is correct. The
server exits cleanly (status 0) on stdin EOF.

**Register it in an MCP client** with a stdio server entry, for example:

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

On Windows, use the absolute path to `millmesh.exe` and escape backslashes in
JSON.

**Transport and handshake.** Messages are newline-delimited JSON objects
(`{"jsonrpc":"2.0",...}\n`) by default; `Content-Length: N\r\n\r\n` framed
messages are also accepted, and each response uses the framing of its request.
Supported protocol versions are `2025-06-18` (also the fallback), `2025-03-26`,
and `2024-11-05`. The server reports `serverInfo: {"name":"millmesh",
"version":"0.1.0"}` and `capabilities.tools.listChanged = false`. Notifications
such as `notifications/initialized` produce no response. Unknown methods return
`-32601`, invalid requests `-32600`, parse errors `-32700` (with `id: null`),
and malformed tool calls `-32602`.

**The four tools** (exact names and arguments are defined in `src/mcp.rs`, the
README and `tools/list`):

| Tool | Arguments | What it does |
|---|---|---|
| `model_dsl` | `source` (required) | Runs a `.mm` program in an isolated temporary directory that is deleted afterwards. Supports `export(m, "name.stl")` (binary STL), `.ascii.stl` or a `"ascii"` argument (ASCII STL), and `.obj` (OBJ). Returns `prints`, `files` (`name`, `format`, `bytes`, `metrics`), top-level `metrics` for the last exported mesh (or the final mesh expression; `null` if none), and `value`. |
| `export_stl` | `source` (required); `format`: `"binary"` (default) or `"ascii"`; optional `save_path` | Evaluates the DSL, takes the last mesh-valued expression, and returns `format`, `bytes`, `encoding` (`base64` for binary, `utf8` for ASCII), `data` (base64 STL or raw ASCII STL text), `metrics`, optional `saved_to`, and optional `prints`. If `save_path` is given, the STL is also written there (relative paths resolve against the server's working directory; nested directories are created). |
| `mesh_info` | **exactly one of** `source`, `stl_base64`, or `path` | Measures a mesh: `source` runs DSL (`format: "dsl"`), `stl_base64` decodes binary/ASCII STL bytes (`format: "stl-binary"` or `"stl-ascii"`), and `path` reads an STL file on the server machine. Returns `format`, `metrics`, plus `bytes` (and `path` for the path form). Passing zero or more than one source is a tool error (`isError: true`). |
| `csg` | `operation`: `union`, `difference`, or `intersection` (aliases `add`, `subtract`/`sub`, `intersect` are accepted and normalized); `a`, `b` (DSL expressions producing meshes) | Runs the boolean and returns `operation` plus `metrics` of the result. A disjoint intersection returns zero-triangle metrics, not an error. |

**What the agent can do once connected:** create primitives and run full `.mm`
programs, apply transforms and CSG booleans, measure solids (volume, surface
area, bounding box, vertex/triangle counts, watertight flag), and export
binary/ASCII STL or OBJ — all through structured tool calls. Successful tool
calls return MCP `content` (one text block of pretty JSON), `structuredContent`
(the same JSON value), and `isError: false`. Tool failures (bad DSL, missing
file, bad base64, multiple `mesh_info` sources) return `isError: true` with an
`Error: ...` text block and no `structuredContent`.

Practical tips:

- Prefer the MCP tools over shelling out when your host supports them: results
  come back structured (metrics and errors as JSON), not terminal text you have
  to parse.
- Have the agent **measure before exporting** and treat `watertight: false` as
  a hard failure.
- Exports inside `model_dsl` (and any DSL program) are confined to the host's
  temporary/output directory: absolute paths, drive prefixes, `:` and `..` are
  rejected. `export_stl`'s optional `save_path` is the explicit escape hatch for
  writing a file outside that directory.
- `mesh_info` with `path` reads an STL file on the server machine by design. If
  your host needs stricter confinement, omit that argument in your tool policy
  and pass `stl_base64` or `source` instead.
- If a tool returns an error, read the message literally — the CLI and DSL
  return the same errors, so you can reproduce any failure from a terminal.
- Every tool that evaluates DSL (`model_dsl`, `export_stl`, `mesh_info` with `source`, and `csg`) uses a fresh temporary directory that is deleted when the call finishes. `model_dsl` files therefore exist only for the duration of the call; use `export_stl`'s `data` field or `save_path` when you need the STL itself.

The README has a minimal JSON-RPC session showing `initialize`, `tools/list`,
and `tools/call` for `model_dsl` and `csg`.

---

## 6. What units does the STL use? Is it millimetres?

**STL has no unit field.** The format stores bare coordinates. millmesh treats
**1 model unit = 1 millimetre** by convention and never rescales on export. The
binary STL header literally says
`millmesh binary STL - units: model units (mm by convention)` (80-byte header).
Most slicers (PrusaSlicer, OrcaSlicer, Bambu Studio, Cura) also assume
millimetres.

So: a box written as `box(40, 20, 5)` exports as coordinates `x = 0…40`,
`y = 0…20`, `z = 0…5`, and loads as a **40 mm × 20 mm × 5 mm** part grounded on
`z = 0`. (Boxes, cylinders, cones, wedges and extrusions are grounded at the
origin; spheres and tori are centred on the origin; `revolve` keeps its
profile's z values.) OBJ is unitless too and follows the same convention.

If your design is in inches, convert before export (multiply by `25.4`; put it
in a variable so the source stays readable). If a slicer asks, the answer is
millimetres. Model coordinates should stay in a comfortable millimetre range
(roughly `0.1`–`1000`) because of the CSG tolerances discussed in
[question 2](#2-how-precise-is-it-is-the-output-really-watertight).

---

## 7. What does a 3D-printing workflow look like?

millmesh is the modeler, not the slicer. The loop:

1. **Describe** the part in a `.mm` file — variables for the dimensions you
   expect to tweak (clearances, wall thickness, hole diameters).
2. **Build and measure.** Check `watertight: true`, a volume in the expected
   range, and a bounding box that matches your intent.
3. **Export** binary STL (compact) or ASCII STL (debuggable), or OBJ if your
   pipeline wants it.
4. **Inspect and slice** in your slicer or viewer (not part of millmesh). Check
   orientation, overhangs, wall count, and fit.
5. **Print and iterate** — change a variable, rebuild, measure, re-export.

Design rules of thumb that save failed prints:

- **Z is up and primitives are easy to ground.** `box`, `cylinder`, `cone`,
  `wedge` and `extrude` already have their base at `z = 0`, so no half-height
  translate is needed. A `sphere(r)` or `torus(R, r)` is centred on the origin:
  translate it up by `r` (or by the needed clearance) to sit on the plate.
  `revolve` places material wherever its profile's z coordinates say.
- **Cut holes with cutters that overshoot.** A grounded cylinder spans `z =
  0…h`; to cut a through-hole in a plate of thickness `t`, make the cutter
  `t + 2 * over` long and translate it by `z = -over`. That puts the end caps
  in air instead of coplanar with the plate faces. Same for pockets and
  windows.
- **Segments:** `48`–`96` for large visible curves, `24`–`32` for small holes,
  and few-segment faceted cutters (for example `sphere(r, 4)`) when you need
  many dimples. More segments means more triangles, larger STL, and slower CSG.
  Segment counts must be integers from 3 to 4096.
- **Clearances for fit:** FDM printers typically need roughly `0.2`–`0.4 mm`
  per side on printed holes and mating parts; resin less. Make it a variable.
- **Wall thickness:** at least two or three perimeters (roughly `0.8`–`1.2 mm`
  on a 0.4 mm nozzle) for functional parts.
- **Avoid kisses.** Overlap boolean operands cleanly; do not make faces exactly
  flush or cylinders exactly tangent (see
  [question 11](#11-my-boolean-result-has-artifacts-or-watertight-false-what-now)).
- **One solid per STL.** Binary STL is one triangle soup; multi-body prints
  belong in a slicer that supports them or in separate files.

---

## 8. How big is millmesh really?

**Target: a sub-2 MB stripped release binary. Measured: 359,424 bytes (351 KiB)
on Windows 11 x86_64 MSVC with Rust 1.100.1.** The release profile in
`Cargo.toml` is built for size (`opt-level = "z"`, LTO, `codegen-units = 1`,
`panic = "abort"`, `strip = true`) and there are zero third-party crates.

Two honest caveats:

- Actual bytes depend on the target triple, Rust toolchain version, and build
  flags. A Windows PE, a Linux ELF, and a macOS Mach-O binary do not weigh the
  same, and Linux/macOS builds are not measured in this repository yet. Debug
  builds are much larger. Measure your own artifact (`ls -l
  target/release/millmesh` or `dir target\release\millmesh.exe`) before quoting
  a number.
- "1 MB" in the tagline describes the order of magnitude we optimize for, not a
  byte-exact guarantee. The project's bar is "under 2 MB, checkable in one
  command", not "fits on a floppy". The CI workflow fails if the release binary
  reaches 2,000,000 bytes.

The library is small enough to vendor into another Rust project, and the docs
and assets in this repository are plain text.

---

## 9. Does it run in the browser or compile to WASM?

**Not in v0.1.** There is no shipped or tested `wasm32` target, no npm package,
and no browser demo. The CLI and MCP server are native binaries that use
stdin/stdout and the filesystem.

That said, the geometry modules (`mesh`, `primitives`, `csg`, `io`) are pure
`std` Rust with no OS-specific calls, and the project has no C dependencies, so
a future WASM build is plausible. It would still need work: the CLI/MCP/file
layers would need a JavaScript or WASI host shim, and WASM binary size is a
separate optimization exercise. Until that exists and is tested, treat "runs in
the browser" as **not supported**.

If you need a browser or edge WASM CAD engine today, sculta publishes a WASM
module (see [COMPARISON.md](COMPARISON.md)).

---

## 10. What are the performance limits?

millmesh is **single-threaded, headless, and CPU-only**. There is no GPU path,
no BVH, no incremental scene graph: every build evaluates the model from
scratch. (A spatial hash is used for vertex welding and T-junction repair, not
for accelerating boolean intersection itself.)

Approximate costs, from cheapest to most expensive:

- **Primitives and transforms:** linear in triangle count; effectively instant
  at agent scale (hundreds to low thousands of triangles).
- **STL import/export:** linear; binary STL is 50 bytes per triangle.
- **Measurements and watertight check:** linear scans with hash maps.
- **CSG booleans:** the dominant cost and the limit. BSP splitting is roughly
  `O(n log n)` on friendly inputs and worse when many triangles straddle many
  planes. Simple primitive cuts take milliseconds. Sequential curved cuts grow
  face counts quickly: 21 cuts with 8-triangle faceted pip cutters
  (`sphere(2.3, 4)`, the shipped dice example) finish in about 0.5–0.7 s in
  release with 4,824 triangles. The same 21 cuts with 10-segment round spheres
  do not finish within 25 seconds in the QA probe and can take minutes with many
  more thousands of faces. Hundreds of booleans on high-polygon operands, or
  booleans against a 100k-triangle imported STL, can likewise take seconds to
  minutes — or hit the recursive BSP stack.

Measured reference numbers (Windows 11, Intel Core i5-10400F, Rust 1.100.1
release build, medians of 7 runs; full table and caveats in the README):

| Operation | Median |
|---|---:|
| `millmesh eval "volume(box(10, 20, 30))"` | 6.4 ms |
| `millmesh eval` box minus 32-segment cylinder | 13.0 ms |
| `millmesh run examples/bracket.mm --out out` | 105.4 ms |
| `millmesh run examples/phone_stand.mm --out out` | 25.0 ms |
| `millmesh run examples/vase.mm --out out` | 27.4 ms |
| `millmesh run examples/dice.mm --out out` | 712.2 ms |
| `millmesh info out/bracket.stl` | 13.0 ms |

Practical guidance:

- Keep **boolean operands coarse**. Set segment counts to the smallest value
  that satisfies print quality (`32`–`64` is usually plenty for holes; 4–8 for
  small dimple cutters if you make many of them).
- Prefer a few large valid cuts over dozens of tiny curved operations, and cut
  the simplest base solid first.
- **Tessellation limits:** segment counts are validated between `3` and `4096`;
  spheres use `max(2, segments / 2)` latitude bands. A `4096`-segment sphere is
  not a good idea for CSG.
- BSP recursion depth means extremely large or adversarial meshes can overflow
  the stack; there is no streaming or out-of-core mode.
- Memory is roughly proportional to vertices plus faces; fine for printable
  parts, not for 3D-scan-sized meshes.
- **Measure on your own hardware.** Different machines and toolchains vary by
  roughly 1.5–2× in the maintainers' spot checks; no performance number is a
  promise across platforms.

---

## 11. My boolean result has artifacts or `watertight: false`. What now?

First, confirm it really is broken: a numeric volume/area that looks wrong,
missing walls in a viewer, or `watertight: false` in the metrics. Then work
through these usual suspects — most agent boolean failures are one of them:

1. **Faces exactly flush (coplanar).** A cutter whose end cap sits exactly on
   the part's surface. **Fix:** overshoot. Make cutters `1–3 mm` longer than the
   material they pass through and shift them so both ends sit in air (for a
   grounded plate `z = 0…t`, use length `t + 2 * over` and translate by
   `z = -over`). Start pockets slightly above the face and end them inside the
   part or in air, not on a face.
2. **Surfaces exactly tangent.** A hole whose edge grazes a wall, or a boss
   that touches a side exactly. **Fix:** change the radius or position so the
   shapes either clearly overlap or clearly don't touch (move by `0.1–0.5 mm`).
3. **Zero-volume kisses.** Two solids that only touch at a face, edge, or
   point, passed to `union`. **Fix:** overlap them by at least `0.1–0.5 mm`
   (interpenetrate), or keep them clearly separate.
4. **Extreme or mixed scale.** Coordinates around `0.001` or `1e6`, or a mix of
   both, break the `1e-6` plane and `2e-6` weld tolerances. **Fix:** model in
   millimetres with dimensions roughly between `0.1` and `1000` per feature.
5. **Over-tessellation and too many curved cutters.** A tiny hole with `128`
   segments, or dozens of sequential cuts with round spheres, produces
   near-degenerate slivers and huge triangle counts. **Fix:** lower segments
   for small features (`24`–`32`, or 4–8 for dimple cutters) and simplify the
   boolean tree.
6. **Bad or empty imported/derived mesh.** An STL with holes, flipped faces, or
   non-manifold edges cannot be made watertight by booleaning it. An empty mesh
   (for example the intersection of disjoint solids) is rejected as a boolean
   operand with an error naming the operand (`csg: first operand mesh is
   empty`). **Fix:** measure the imported mesh first (`watertight(m)`); repair
   it in a mesh tool or start from primitives.
7. **Legitimate topology change.** Difference can split a part into pieces or
   remove it entirely. Check the bounding box and volume; an empty intersection
   is valid at the end of a chain, just not as an input to another boolean.
8. **T-junctions that the repair pass could not resolve.** millmesh already
   welds vertices with a 27-neighbour spatial hash (`2e-6`) and splits unmatched
   edges at vertices lying on them (`5e-6` projection tolerance, up to 32
   passes). If `watertight` is still `false`, the remaining cause is usually a
   sliver, coplanar overlap, or tolerance mismatch from items 1–5. **Fix:**
   simplify the cut (fewer features, fewer segments), reorder operations so
   the hardest cut happens on the simplest solid, nudge a dimension by
   `0.05–0.2 mm`, or split the difference into separate steps. The kernel
   reports the failure via `watertight: false`; it does not hide it.

Verification habit: after every build, check `watertight == true`, `volume > 0`
and plausible, bounding box matching your intent, and triangle count sane.
Then look at the STL before printing.

If a boolean still fails, millmesh's BSP engine is the limit — not your prompt.
Use manifold3d, sculta, Blender's exact solver, or CadQuery for that model.

---

## 12. What license is millmesh under? Can I use it commercially?

**MIT.** `Cargo.toml` declares `license = "MIT"`, and the repository ships the
corresponding `LICENSE` file. In plain terms:

- You may use, copy, modify, merge, publish, distribute, sublicense, and sell
  copies of millmesh, including in closed-source and commercial products.
- You must keep the copyright notice and permission notice with substantial
  copies.
- The software comes **as is**, with no warranty of any kind. If a printed part
  fails or a tolerance is wrong, that is on the design and the printer, not the
  authors.

**Your models are yours.** STL/OBJ files and `.mm` files you author are not
derived from millmesh source code in any way that restricts them; the MIT
license covers the kernel, not your part designs.

**Compare before you copy code.** sculta is **GPL-3.0-or-later** and Blender
and OpenSCAD are GPL too; copying snippets from GPL projects into a
closed-source product has consequences that copying from an MIT project does
not. CadQuery and manifold3d are Apache-2.0. See
[COMPARISON.md](COMPARISON.md) for the matrix.

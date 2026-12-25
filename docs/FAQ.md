# millmesh FAQ

Twelve real questions, answered plainly. If an answer says "not in v0.1", it
means not in v0.1 — check the repository before assuming it landed later.

*Last reviewed: 2026-12-25.*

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
   is about **99.84%** of the analytic circle area (approximate, analytic
   figure); with `n = 32`, about 99.36%. Choose segment counts for your
   tolerance; the DSL guide suggests sensible defaults.
2. **CSG works on a tolerance.** The BSP boolean treats vertices within
   `1e-6` model units of a plane as lying on it, and welds output vertices on a
   `1e-6` grid. Coordinates should look like millimetre-scale numbers (roughly
   `0.1` to `1000`), not micrometres (`0.001`) or kilometres (`1000000`).

**Watertightness.** `watertight: true` comes from a real topological check, not
from wishful thinking. Vertices are quantized on a tolerance grid (`1e-5` model
units by default); every directed triangle edge must occur exactly once and
must have exactly one opposite edge; degenerate triangles fail the check. For a
closed solid you also get a positive signed volume.

Caveats worth knowing:

- **Watertight is not the same as printable.** The check does not look for
  self-intersections, zero-thickness walls, or floating shells inside one
  another. Inspect the exported STL in a slicer or mesh viewer before printing
  anything expensive.
- **STL is single precision.** Binary STL stores coordinates as `f32`, and the
  ASCII writer prints scientific notation with six fractional digits. The
  kernel's `f64` precision is rounded on export. Don't design features at
  micron scale and expect STL to preserve them.
- **Imported STL is welded** on a `1e-6` grid and re-indexed; an STL that was
  not watertight on disk will not become watertight just because it was
  imported.

Always read the metrics after a build; never assume `watertight` is `true`.

---

## 3. How robust is CSG?

**Good for everyday agent parts; not a certified solid modeler.** millmesh uses
BSP-tree booleans (the classic csg.js approach, reimplemented in Rust with
`f64`), with `union`, `difference`, and `intersection`.

Where it shines:

- Splitting polygons along exact intersection planes keeps flat faces flat — a
  40 mm plate stays a 40 mm plate, with no voxel grid and no staircase edges.
- Primitive-versus-primitive cuts whose operands overlap cleanly (pockets,
  holes, slots, windows, stepped bosses) are the well-trodden path and are
  covered by the test suite.
- There is no resolution or grid parameter to tune.

Where it bites, stated honestly in `src/csg.rs`:

- **Coplanar and near-tangent surfaces.** Faces that lie exactly on the same
  plane, or cylinders tangent to a wall, can produce slivers, missing faces, or
  a `watertight: false` result. The `1e-6` plane tolerance decides these cases.
- **T-junctions.** Splitting can leave a vertex on the interior of a
  neighbouring edge. The watertight check reports the truth instead of hiding
  it; most primitive cuts are fine, but adversarial meshes can fail it.
- **Scale sensitivity.** Micrometre-scale coordinates or wildly mixed scales
  break tolerance assumptions. Model in millimetres.
- **Recursion depth.** BSP construction is recursive. Huge or adversarial
  meshes can exhaust the stack; agent-scale scenes of tens to a few hundred
  primitives are the intended regime.
- **Speed.** A BSP boolean is not as fast as a BVH-accelerated kernel on
  high-polygon operands, and repeated booleans on dense meshes get slow.

If you need maximum robustness on hard booleans, manifold3d, sculta, OCCT
(CadQuery), or Blender's exact solver are stronger. If a millmesh boolean fails,
see [question 11](#11-my-boolean-result-has-artifacts-or-watertightfalse-what-now).

---

## 4. Why zero dependencies? Why no crates?

`Cargo.toml` has an empty `[dependencies]` section: millmesh is **std-only**,
on Rust 1.74+. No serde, no clap, no nalgebra, no external JSON, parser, or MCP
crate.

Why:

- **Size.** The release profile is tuned for a sub-2 MB binary: `opt-level =
  "z"`, LTO, one codegen unit, `panic = "abort"`, stripped symbols. Every
  dependency is code you ship.
- **Trust and auditability.** An agent that runs a CAD binary in its sandbox
  should not need to trust a 300-crate tree. The entire dependency surface is
  `std`.
- **Build speed and offline builds.** `cargo build --release` works in
  air-gapped environments with no registry access, no vendoring, and no
  version-resolution drift.
- **Stability.** No upstream crate can break millmesh's build. The trade-off is
  that millmesh owns its JSON codec, `.mm` parser, CLI argument parsing, MCP
  stdio framing, and linear algebra — and those are smaller and less general
  than the crates you might otherwise pick.

"No crates" means no third-party crates. It does not mean no `std`, and it does
not stop *you* from depending on millmesh from a project that has other
dependencies.

---

## 5. How do I use millmesh from my agent over MCP?

millmesh ships a **Model Context Protocol** server that speaks JSON-RPC over
stdio, so any MCP-capable client (Claude Code, Codex, Cursor, OpenCode, or your
own host) can call the kernel as tools without shelling out.

**Start the server** (from the built binary; see the README for the current
invocation):

```bash
millmesh mcp
```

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

**What the agent can do once connected:** create primitives and run `.mm`
source, apply transforms and CSG booleans, measure the current solid (volume,
surface area, bounding box, triangle count, watertight flag), and export
STL/OBJ — all through structured tool calls whose replies are compact JSON.

Practical tips:

- Prefer the MCP tools over shelling out when your host supports them: results
  come back structured (metrics and errors as JSON), not as text you have to
  parse.
- Have the agent **measure before exporting** and treat `watertight: false` as
  a hard failure.
- Use absolute paths for any export destination, and keep the working
  directory inside the project folder your host trusts.
- If a tool returns a parse or geometry error, read the message literally — the
  CLI and DSL return the same errors, so you can reproduce any failure from a
  terminal.

The exact tool names and arguments are defined in the repository's MCP module
and README; the canonical set mirrors the CLI verbs: build/eval a model,
measure it, and export it.

---

## 6. What units does the STL use? Is it millimetres?

**STL has no unit field.** The format stores bare coordinates. millmesh treats
**1 model unit = 1 millimetre** by convention and never rescales on export. The
binary STL header literally says "units: model units (mm by convention)". Most
slicers (PrusaSlicer, OrcaSlicer, Bambu Studio, Cura) also assume millimetres.

So: a box written as `40 × 20 × 5` exports as coordinates `-20…20`, `-10…10`,
`-2.5…2.5`, and loads as a **40 mm × 20 mm × 5 mm** part. OBJ is unitless too
and follows the same convention.

If your design is in inches, convert before export (multiply by `25.4`; do it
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

- **Z is up.** Place the flat base at `z = 0` by translating the part up by
  half its height, or leave it centred and let the slicer drop it — but be
  deliberate.
- **Cut holes with cutters that overshoot.** Make a hole cylinder longer than
  the part so its end caps never sit coplanar with a face. Same for pockets and
  windows.
- **Segments:** `48`–`96` for large visible curves, `24`–`32` for small holes.
  More segments means more triangles, larger STL, and slower CSG.
- **Clearances for fit:** FDM printers typically need roughly `0.2`–`0.4 mm`
  per side on printed holes and mating parts; resin less. Make it a variable.
- **Wall thickness:** at least two or three perimeters (roughly `0.8`–`1.2 mm`
  on a 0.4 mm nozzle) for functional parts.
- **Avoid kisses.** Overlap boolean operands cleanly; do not make faces exactly
  flush or cylinders exactly tangent (see [question 11](#11-my-boolean-result-has-artifacts-or-watertightfalse-what-now)).
- **One solid per STL.** Binary STL is one triangle soup; multi-body prints
  belong in a slicer that supports them or in separate files.

---

## 8. How big is millmesh really?

**Target: a sub-2 MB stripped release binary.** The release profile in
`Cargo.toml` is built for size (`opt-level = "z"`, LTO, `codegen-units = 1`,
`panic = "abort"`, `strip = true`) and there are zero third-party crates.

Two honest caveats:

- Actual bytes depend on the target triple, Rust toolchain version, and build
  flags. A Windows PE, a Linux ELF, and a macOS Mach-O binary do not weigh the
  same. Debug builds are much larger. Measure your own artifact (`ls -lh
  target/release/millmesh`, or `dir` on Windows) before quoting a number.
- "1 MB" in the tagline describes the order of magnitude we optimize for, not a
  byte-exact guarantee. The project's bar is "under 2 MB, checkable in one
  command", not "fits on a floppy".

The library is small enough to vendor into another Rust project, and the docs
and assets in this repository are plain text.

---

## 9. Does it run in the browser or compile to WASM?

**Not in v0.1.** There is no shipped or tested `wasm32` target, no npm package,
and no browser demo. The CLI and MCP server are native binaries that use
stdin/stdout and the filesystem.

That said, the geometry modules (`mesh`, `primitives`, `csg`, `io`) are pure
`std` Rust with no OS-specific calls, and the project already avoids C
dependencies, so a future WASM build is plausible. It would still need work:
the CLI/MCP/file layers would need a JavaScript or WASI host shim, and WASM
binary size is a separate optimization exercise. Until that exists and is
tested, treat "runs in the browser" as **not supported**.

If you need a browser or edge WASM CAD engine today, sculta publishes a WASM
module and npm package (see [COMPARISON.md](COMPARISON.md)).

---

## 10. What are the performance limits?

millmesh is **single-threaded, headless, and CPU-only**. There is no GPU path,
no BVH, no spatial index, and no incremental scene graph: every build evaluates
the model from scratch.

Approximate costs, from cheapest to most expensive:

- **Primitives and transforms:** linear in triangle count; effectively instant
  at agent scale (hundreds to low thousands of triangles).
- **STL import/export:** linear; binary STL is 50 bytes per triangle.
- **Measurements and watertight check:** linear scans with hash maps.
- **CSG booleans:** the dominant cost and the limit. BSP splitting is roughly
  `O(n log n)` on friendly inputs and worse when many triangles straddle many
  planes. Booleans on two primitives take milliseconds; dozens of booleans on
  medium meshes are fine; hundreds of booleans on high-polygon operands or
  booleans against a 100k-triangle imported STL can take seconds to minutes —
  or hit the recursive BSP stack.

Practical guidance:

- Keep **boolean operands coarse**. Set segment counts to the smallest value
  that satisfies print quality (`32`–`64` is usually plenty).
- Prefer a few large valid cuts over dozens of tiny operations.
- **Tessellation limits:** segment counts are validated between `3` and `4096`;
  spheres use `max(2, segments / 2)` latitude bands. A `4096`-segment sphere is
  not a good idea for CSG.
- BSP recursion depth means extremely large or adversarial meshes can overflow
  the stack; there is no streaming or out-of-core mode.
- Memory is roughly proportional to vertices plus faces; fine for printable
  parts, not for 3D-scan-sized meshes.
- **Measure on your own hardware.** No benchmark numbers are promised here
  because target machines, toolchains, and models vary too much.

---

## 11. My boolean result has artifacts or `watertight: false`. What now?

First, confirm it really is broken: a numeric volume/area that looks wrong,
missing walls in a viewer, or `watertight: false` in the metrics. Then work
through these usual suspects — most agent boolean failures are one of them:

1. **Faces exactly flush (coplanar).** A cutter whose end cap sits exactly on
   the part's surface. **Fix:** overshoot. Make cutters `1–2 mm` longer than
   the material they pass through, and start pockets slightly above the face.
2. **Surfaces exactly tangent.** A hole whose edge grazes a wall, or a boss
   that touches a side exactly. **Fix:** change the radius or position so the
   shapes either clearly overlap or clearly don't touch (move by `0.05`–`0.2
   mm`).
3. **Zero-volume kisses.** Two solids that only touch at a face, edge, or
   point, passed to `union`. **Fix:** overlap them by at least `0.1–0.5 mm`
   (interpenetrate) or keep them separate.
4. **Extreme or mixed scale.** Coordinates around `0.001` or `1e6`, or a mix of
   both, break the `1e-6` tolerance assumptions. **Fix:** model in millimetres
   with dimensions roughly between `0.1` and `1000` per feature.
5. **Slivers from over-tessellation.** A tiny hole with `128` segments produces
   near-degenerate triangles. **Fix:** lower segments for small features
   (`24`–`32`).
6. **Bad imported mesh.** An STL with holes, flipped faces, or non-manifold
   edges cannot be made watertight by booleaning it. **Fix:** measure the
   imported mesh first; repair it in a mesh tool or start from primitives.
7. **Legitimate topology change.** Difference can split a part into pieces,
   or remove it entirely (disjoint intersection returns an empty mesh). Check
   the bounding box and volume; an empty result is not always an error.
8. **T-junctions from BSP splitting.** Some inputs leave a vertex on the
   interior of a neighbouring edge. **Fix:** simplify the cut (fewer,
   overlapping-in-one-axis features), reorder operations so the hardest cut
   happens on the simplest solid, nudge a dimension by `0.01–0.1 mm`, or split
   the difference into separate steps. The kernel reports the failure via
   `watertight: false`; it does not hide it.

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

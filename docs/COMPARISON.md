# millmesh vs. the alternatives

An honest comparison against five tools people actually reach for when they want
code-driven 3D geometry: **sculta**, **headless Blender (`bpy`)**, **OpenSCAD**,
**CadQuery**, and **manifold3d**.

> **Freshness note (2026-12-25).** millmesh is v0.1.0 and changing daily; the
> millmesh column describes the surfaces this repository ships or targets at
> v0.1.0. The sculta column reflects its public GitHub repository
> (`wrong-nebula/sculta`) and README as read on 2026-12-25. The other columns
> describe stable, well-known characteristics of those projects. Versions move:
> re-check anything you are about to quote in a purchasing or architecture
> decision.

---

## The one-paragraph version

**millmesh** is a small, dependency-free, pure-Rust **mesh** kernel with a
friendly DSL, a CLI, and an MCP server, built so an AI agent can model simple
parametric parts and export printable STL/OBJ with almost zero install weight.
**sculta** is the closest neighbour: also pure-Rust and agent-first, but much
broader — 20 import/export formats, built-in PNG/SVG rendering, recovery and
repair tooling, and STEP export from an analytic B-rep path. **Headless Blender**
is the general-purpose heavyweight: anything visual or mesh-editing-heavy, at
the cost of a ~1 GB install and `bpy` scripting. **OpenSCAD** is the classic
script-CSG tool, mature but slow on big CSG trees and with no agent interface of
its own. **CadQuery** is the Python parametric B-rep choice when you need STEP
and real CAD operations (fillets, shells, faces), backed by OpenCASCADE.
**manifold3d** is the strongest mesh-boolean library, but it is a library, not a
modeling environment for agents.

If you need STEP, fillets, or rendering, millmesh is not the tool — yet. If you
need a tiny offline binary that an agent can drive end-to-end to produce a
watertight STL, millmesh is aimed exactly at that.

---

## Head-to-head matrix

| Dimension | **millmesh** | **sculta** | **Headless Blender** | **OpenSCAD** | **CadQuery** | **manifold3d** |
|---|---|---|---|---|---|---|
| **What it is** | Mesh kernel + DSL + CLI + MCP, single Rust crate | Polyhedral/agent-native modeling engine + CLI + MCP + WASM, Rust workspace | Full 3D creation suite scripted in Python (`bpy`), run with `--background` | Script-driven CSG modeler (desktop + CLI) | Python parametric CAD on OpenCASCADE (OCCT) | C++ manifold-geometry library with Python bindings |
| **Kernel model** | Indexed triangle mesh, `f64`; BSP-tree CSG | Polyhedral mesh kernel, watertight manifold focus; analytic B-rep **STEP export** path | Polygon mesh + modifiers; boolean modifier solvers | CGAL Nef polyhedra / polyhedron mesh (mesh output) | Boundary representation (B-rep), NURBS surfaces | Manifold triangle/polygon mesh (guaranteed manifold output) |
| **Primary language** | Rust (std only) | Rust (workspace, WASM + native) | C/C++ with Python API | C++ (Qt desktop app) | Python + C++ (OCCT) | C++ with Python bindings |
| **DSL / authoring** | `.mm` files (variables, chaining, CSG, export, print) | `Sculta-Pipe` declarative pipe language with selectors, macros, assertions | Python scripts using `bpy` / `bmesh` | `.scad` language (variables, modules, `union`/`difference`/`hull`/`minkowski`) | Python fluent API (`cq.Workplane`) | Imperative host-language API (C++/Python) |
| **CSG engine** | BSP trees; `union`, `difference`, `intersection`; 1e-6 plane tolerance | BVH-accelerated localized mesh booleans; strict mode with rollback; smooth SDF blend ops | Exact / Fast / Manifold boolean solvers | CGAL exact-ish booleans (slow on large trees) | OCCT boolean ops on B-rep | Guaranteed-manifold boolean ops; fast, purpose-built |
| **Robustness reputation** | Good for primitive-vs-primitive cuts with modest overlaps; T-junctions and coplanar/tangent cases are real risks (see [FAQ](FAQ.md#3-how-robust-is-csg)) | Mature, heavily benchmarked by its authors; strict mode refuses approximate booleans | Exact solver is capable; results depend on clean, non-self-intersecting input | Very reliable topologically; can be slow and memory-hungry | Very robust general B-rep booleans; OCCT quirks exist | Best-in-class for mesh booleans; inputs must be manifold |
| **Built-in measurements** | Volume, surface area, triangle/vertex counts, watertight flag, bounding box | Volume, extents, section area, clearance, wall thickness, feature extraction | Via Python (`bmesh`/`mathutils`), no one-call metrics | Limited; via `surface()`? no — custom scripts or external tools | Yes (volume, area, bounding box, distances) | Yes (genus, volume, surface area, bounding box) |
| **Import / export** | STL (binary + ASCII) and OBJ export; STL (binary + ASCII) import | ~20 formats incl. STL, OBJ, 3MF, GLB/glTF, PLY, OFF, STEP export, DXF/SVG, USDZ, FBX, and more | STL, OBJ, glTF/GLB, FBX, Alembic, USD, PLY, and many more via Python/add-ons | STL, 3MF, AMF, DXF, SVG, PNG preview, CSG | STEP, STL, 3MF, DXF, SVG, VRML, AMF, glTF (via addons) | Library-level mesh I/O via `Mesh`/`MeshGL`; no consumer file formats |
| **Rendering / preview** | None (headless numbers only) | Built-in zero-GPU 4-view PNG/JPEG renderer, SVG/PDF blueprints | Full renderer (Cycles/EEVEE) + viewport (headless render possible) | OpenCSG preview window, PNG export | No first-class renderer (VTK/OCP viewers are separate) | None |
| **Agent interface** | MCP server over stdio + CLI | MCP server (4 tools), CLI, agent skills, GBNF grammar | DIY: agents write `bpy` scripts and shell out | DIY: agents write `.scad` files and shell out | DIY: agents write Python and shell out | DIY: agents write Python/C++ and import the library |
| **Install footprint** | Target: sub-2 MB release binary, zero third-party crates (verify per platform) | Repo tagline says "1.2 MB pure-Rust"; README (Dec 2026) reports **2.96 MB WASM** and **~5.7–7.2 MB native** | ~1 GB (≈953 MB install cited in sculta's benchmark) | Tens of MB installer (approximate; varies by platform) | Python env + OCCT: hundreds of MB to ~1 GB (approximate) | Small native library; Python wheel in the single-digit MB range (approximate; verify) |
| **License** | **MIT** | **GPL-3.0-or-later** | GPL-3.0-or-later (Blender as a whole) | GPL-2.0-or-later | Apache-2.0 (CadQuery); OCCT is LGPL-2.1 with exception | Apache-2.0 |
| **Runs offline / air-gapped** | Yes, one static-ish binary | Yes | Yes, once the ~1 GB install exists | Yes | Yes, once installed | Yes, once built/installed |

---

## Feature checklist

Legend: ✅ built in · ⚠️ partial, indirect, or DIY · ❌ not available.

| Capability | **millmesh** | **sculta** | **Headless Blender** | **OpenSCAD** | **CadQuery** | **manifold3d** |
|---|---|---|---|---|---|---|
| Parametric primitives (box, sphere, cylinder, cone, torus, wedge) | ✅ | ✅ | ✅ (operators) | ✅ | ✅ | ✅ |
| Transforms (translate, rotate, scale, mirror) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Extrude 2D profile | ✅ (polygon, concave OK) | ✅ (2D sketches → extrude) | ⚠️ (bmesh/modifiers) | ✅ (`linear_extrude`) | ✅ | ✅ |
| Revolve 2D profile | ✅ (`(r, z)` profile) | ✅ | ⚠️ (modifiers/bmesh) | ✅ (`rotate_extrude`) | ✅ | ✅ |
| Union / difference / intersection | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Smooth/blended booleans | ❌ | ✅ (`smooth_*`) | ⚠️ (remesh tricks) | ❌ | ⚠️ (fillets after booleans) | ❌ (not built in) |
| Bevel / fillet / chamfer | ❌ | ✅ | ⚠️ (modifiers/bevel tool) | ⚠️ (`minkowski`, `offset`) | ✅ | ❌ |
| Shell / solidify | ❌ | ✅ | ⚠️ (Solidify modifier) | ❌ (offset hacks) | ✅ | ❌ |
| Loft / sweep / text / threads | ❌ | ✅ | ⚠️ (curves/modifiers) | ⚠️ (linear_extrude of text; no loft) | ✅ | ⚠️ (sweep only, no text) |
| Booleans on 2D profiles | ❌ | ✅ | ⚠️ | ✅ (`difference()` in 2D) | ✅ | ❌ |
| Watertightness check | ✅ | ✅ | ⚠️ (manual `bmesh` checks) | ⚠️ (CGAL output usually closed; no one-call flag) | ⚠️ (B-rep validity, not mesh flag) | ✅ |
| One-call measurements JSON | ✅ | ✅ | ❌ | ❌ | ⚠️ | ⚠️ |
| Spatial assertions / clearance checks | ❌ | ✅ | ❌ | ❌ | ⚠️ (DIY) | ❌ |
| Prebuilt DSL + CLI + MCP in one binary | ✅ | ✅ (separate CLI/MCP packages) | ❌ (DIY scripts) | ⚠️ (CLI only) | ❌ (DIY) | ❌ (library only) |
| STL export / import | ✅ / ✅ | ✅ / ✅ | ✅ / ✅ | ✅ / ✅ | ✅ / ✅ | ⚠️ (mesh I/O) |
| OBJ export / import | ✅ / ❌ (export only) | ✅ / ✅ | ✅ / ✅ | ⚠️ export / ✅ import | ✅ / ✅ | ❌ |
| 3MF | ❌ | ✅ | ✅ | ✅ | ✅ | ❌ |
| STEP (B-rep) | ❌ | ✅ (export; import via companion) | ❌ | ❌ | ✅ | ❌ |
| glTF / GLB | ❌ | ✅ | ✅ | ❌ | ⚠️ | ❌ |
| PNG / SVG preview or blueprint | ❌ | ✅ | ✅ (PNG via render) | ✅ (PNG preview) | ❌ | ❌ |
| WASM / browser build | ❌ (not shipped in v0.1) | ✅ (2.96 MB WASM) | ❌ | ❌ | ❌ | ⚠️ (embeddable C++, not the main path) |
| Zero third-party dependencies | ✅ | ❌ (workspace, vendored pieces) | ❌ | ❌ (Qt, CGAL, etc.) | ❌ (OCCT, many Python deps) | ❌ (Clipper2 and others) |
| Permissive license (MIT/Apache) | ✅ MIT | ❌ GPL-3.0-or-later | ❌ GPL-3.0-or-later | ❌ GPL-2.0-or-later | ✅ Apache-2.0 (OCCT LGPL exception) | ✅ Apache-2.0 |

"Not available in millmesh" means **not in v0.1**. Check the repository and
issues before assuming a roadmap item has landed.

---

## Notes on each alternative

### sculta (wrong-nebula/sculta)

The closest project in spirit and the one agents are most likely to compare
millmesh to. As of 2026-12-25 its repository advertises a pure-Rust 3D modeling
engine for AI agents, an alternative to headless Blender, with a `Sculta-Pipe`
DSL, 4-tool MCP server, WASM/npm distribution, a zero-GPU studio renderer,
roughly 20 import/export formats (including STEP export), topology repair,
decimation, assertions, linting, and a large benchmark suite. It is
GPL-3.0-or-later and accepts contributions by issue only.

**Where sculta is clearly ahead of millmesh**

- Far broader feature set: bevels, shell, subsurf, loft, sweep, threads, text,
  2D booleans, smooth SDF booleans, repair/heal, decimation, sections.
- Much richer format support, including 3MF, GLB/glTF, USDZ, PLY, STEP export,
  DXF/SVG.
- Built-in rendering and technical blueprints — an agent can *see* its part
  without any external tool.
- WASM/npm distribution and a much longer list of agent integrations.
- More mature CSG (BVH-accelerated, strict-mode rollback) and an extensive
  public benchmark corpus.

**Where millmesh differs, honestly**

- **License:** MIT vs GPL-3.0-or-later. If you need to embed a kernel in a
  closed-source or permissively licensed product, millmesh's MIT terms are
  simpler.
- **Dependency and concept count:** single crate, zero third-party crates, a
  deliberately small DSL and API surface that fits in a short prompt. Sculta is
  a multi-crate workspace with a much larger language and tool surface.
- **Footprint claims:** sculta's repository tagline says "1.2 MB", while its
  README (2026-12-25) reports a 2.96 MB optimized WASM module and ~5.7–7.2 MB
  native binaries. millmesh targets a sub-2 MB native release binary via
  `opt-level = "z"`, LTO, stripping, and zero dependencies; always measure your
  own platform's artifact.
- **Scope:** millmesh does fewer things. If you need STEP, rendering, 3MF, or
  fillets, use sculta (or CadQuery) today.

### Headless Blender (`blender --background --python script.py`)

The most capable option by a wide margin: full mesh editing, modifiers,
solvers, rendering, and export to almost any 3D format. It is also the heaviest
and least "CAD-like" for agents: `bpy` scripts are verbose, operator context is
finicky in background mode, and success rates for free-form agent scripting
depend heavily on the model. Startup plus scene setup is seconds, not
milliseconds, and the install is ~1 GB. License is GPL-3.0-or-later.

**Choose Blender when** you need rendering, complex mesh editing, organic
shapes, rigging, or glTF/FBX exchange. **Do not choose it** to cut three holes in
a bracket inside a sandboxed agent VM that cannot afford the install.

### OpenSCAD

The original "code CAD for makers": a readable `.scad` language where
`difference() { cube(...); cylinder(...); }` *is* the model. Booleans use CGAL,
so output is usually watertight, but complex trees (many holes, `minkowski()`,
high `$fn`) can take tens of seconds to minutes and a lot of RAM. No built-in
MCP server or JSON measurement API; agents typically write `.scad` files and
shell out to `openscad -o out.stl model.scad`. GPL-2.0-or-later. Good for
humans; less ergonomic for a tool-calling agent that wants structured metrics
back.

### CadQuery

Python parametric CAD built on OpenCASCADE. This is the right choice when
"real CAD" matters: B-rep solids, fillets, chamfers, shells, STEP export, and
manufacturing-grade geometry. The costs are a heavy Python/OCCT environment,
slower startup, and a large API (great power, more tokens to learn). There is
no first-class MCP server or `.mm`-style one-file DSL; agents drive it by
writing Python. Apache-2.0 (CadQuery), with OCCT under LGPL-2.1 with an
exception.

### manifold3d

A focused C++ library for guaranteed-manifold boolean operations and mesh
construction, with Python bindings (and the boolean engine behind modern
OpenSCAD). Its robustness and speed on mesh booleans are better than a BSP
kernel like millmesh's. But it is a library: no DSL, no CLI, no MCP server, no
STL/OBJ/3MF reader/writer, no rendering. Agents must write host code and bring
their own file I/O. Apache-2.0. If you are building your *own* mesh modeling
product, manifold3d is an excellent kernel to evaluate; if you want an agent to
ship a bracket in one tool call, millmesh packages the whole loop.

---

## When to choose what

| Your situation | Best pick |
|---|---|
| Agent in a sandbox needs a bracket, stand, dice, vase, or enclosure as STL, offline, in seconds | **millmesh** |
| You need STEP, 3MF, GLB, renders, bevels, fillets, shells, or 2D booleans from an agent today | **sculta** (or **CadQuery** for STEP-first Python workflows) |
| You need photoreal or diagnostic renders, organic modeling, rigging, or FBX/glTF | **Headless Blender** |
| You already know OpenSCAD and want a mature, human-friendly script CSG tool | **OpenSCAD** |
| You need true B-rep CAD with STEP export and fillets in Python | **CadQuery** |
| You are embedding robust mesh booleans into your own C++/Python software | **manifold3d** |
| You need a permissively licensed (MIT) tiny Rust kernel you can vendor and extend | **millmesh** |

---

## What millmesh is not (yet)

Stated plainly so nobody is surprised:

- **Not a B-rep kernel.** No NURBS, no analytic surfaces, no STEP. Curved
  surfaces are tessellated triangles.
- **Not a renderer.** There is no image or viewport output; measure and export,
  then view the STL in your slicer or viewer.
- **Not a CAD feature suite.** No fillets, chamfers, bevels, shells, lofts,
  sweeps, text, or parametric constraints beyond variables in `.mm` files.
- **Not a battle-tested boolean engine.** BSP-tree CSG is simple and exact on
  planes, but manifold3d, sculta, OCCT, and Blender's exact solver are more
  robust on hard inputs.
- **Not feature-parity with sculta.** Sculta is a much larger project. millmesh
  competes on size, dependency freedom, license, and a small surface an agent
  can hold in context.

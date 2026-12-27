# Glossary

Plain-language definitions of the geometry, file-format, and 3D-printing terms used across the millmesh documentation. Each entry says what the term means, why it matters when you model with millmesh, and the mistake it most often prevents.

millmesh is a **mesh kernel**: it builds, combines, measures, and exports indexed triangle meshes. Several entries below describe ideas from other kinds of CAD software (B-rep, SDF) so you can tell where millmesh fits and what it deliberately does not do.

## Core terms (A–Z)

### B-rep (boundary representation)

A way of storing a solid as an exact mathematical boundary: faces lying on analytic surfaces (planes, cylinders, NURBS) trimmed by edges and vertices, with a topological record of which face meets which edge. STEP, IGES, and Parasolid files are B-rep formats, and CAD systems such as CadQuery/OCCT, Fusion 360, and SolidWorks are built on it. B-rep supports exact arcs, fillets, shells, and face-level editing, at the cost of a much larger kernel.

**B-rep versus mesh:** a B-rep stores the *description* of the surface; a mesh stores a *triangulated approximation* of it. A cylinder in B-rep is one cylindrical face with a radius; in a mesh it is a 64-sided (or n-sided) prism. millmesh is a mesh kernel and does not read or write B-rep formats, so there is no STEP import/export, no true fillet operation, and no face-level editing. What it produces is the format slicers actually consume.

### Boolean operations

Set operations on solids: `union` (everything in A or B), `difference` (everything in A that is not in B), and `intersection` (everything in both A and B). In a solid modeler the operations are *regularized*, meaning the result is always a proper solid rather than a loose sheet or edge. Order matters: `A - B` is not `B - A`. In millmesh, booleans are available as `union`, `difference`, and `intersection` and are computed with BSP trees. A handy convention for prompts and scenes: start from the largest solid, union everything that adds material, then subtract every hole, pocket, and cutout.

### Bounding box

The smallest axis-aligned box that contains all vertices of a mesh, reported as a `min` corner, a `max` corner, and a `size` (`max - min`) in X, Y, Z. It is a cheap sanity check that a model has the expected overall size and position. It says nothing about shape: a diagonal rod and its bounding box can have very different volumes.

### BSP tree (binary space partitioning)

A tree that recursively splits space with planes. Polygon-based CSG uses it as follows: pick a polygon's plane as the splitter, sort all polygons into those in front of, behind, and on the plane (splitting any that straddle it), and recurse on the two sides. To combine solids A and B, polygons are classified as inside, outside, or on the surface of the other solid, then clipped and recombined to produce the union, difference, or intersection. The classic open-source implementation of this idea is `csg.js`; millmesh uses BSP-tree booleans with `f64` arithmetic and a small plane tolerance.

BSP has two practical consequences. Good: splits happen along exact intersection planes, so flat faces stay flat and a 40 mm plate does not turn into a staircase. Bad: exactly coplanar or tangent faces, T-junctions, and very large or very tiny coordinate values can produce slivers, gaps, or a failed boolean. The BSP tree is also recursive, so deeply nested or massive meshes can exhaust the stack.

### CSG (constructive solid geometry)

The technique of describing a solid by combining simple primitives with boolean operations and transforms: "a box, minus a cylindrical cavity, plus four bosses, minus a slot array." The result is a *CSG tree* whose leaves are primitives and whose internal nodes are booleans and transforms. CSG is how millmesh models parts, and how it can be described in the `.mm` DSL, through the CLI or MCP tools, or in Rust.

### Degenerate triangle

A triangle with zero area: all three vertices collinear, two vertices at the same position after welding, or repeated indices. Its normal is the zero vector, it contributes nothing to volume or surface area, and it makes side-of-plane tests unreliable. millmesh rejects degenerate triangles in its watertight check and returns errors when a boolean operand degenerates into zero-volume geometry.

### Extrude and revolve

Two ways to turn a 2D outline into a solid. **Extrude** sweeps a closed polygon along a straight line (in millmesh, a simple 2D polygon in the XY plane swept along Z, with concave outlines allowed and triangulated by ear clipping). **Revolve** spins a closed 2D profile around an axis (in millmesh, an `(r, z)` profile around the Z axis; profile points with `r = 0` collapse onto the axis so solid shapes with a floor, such as vases and knobs, are possible). Both are exposed as primitives (`extrude`, with the alias `prism`, and `revolve`).

### Indexed triangle mesh

A mesh stored as two lists: unique vertex positions and triangles that refer to them by index (`u32` in millmesh). Sharing vertices keeps the data small and makes edge adjacency cheap to compute. The alternative, a *triangle soup* like STL, repeats every vertex for every triangle, so "is this edge shared by two faces?" depends on coordinates matching closely enough. millmesh exports STL as a soup (the format requires it) and re-welds imported STL back into an indexed mesh.

### Manifold

A surface where every point has a neighbourhood that looks like a flat disk: every edge is shared by exactly two faces, and the faces around each vertex form a single fan. A *non-manifold* edge is shared by three or more faces, or by one face (an open boundary). A *bow-tie* vertex joins two separate fans at a single point. Manifold meshes are what slicers, booleans, and volume integrals expect.

**Manifold versus watertight:** "watertight" (or "closed") means there is no open boundary: every edge is paired with exactly one other triangle. For ordinary solids, watertight + consistently wound + no self-intersections is what makes the enclosed volume meaningful. Use "watertight" for the check millmesh reports and "manifold" for the general property; the terms overlap heavily in everyday use.

### Mesh

A surface represented as a collection of flat polygons, triangles in millmesh's case, defined by vertex coordinates. A closed triangle mesh is a polyhedral approximation of a solid's boundary. It has no notion of "cylinder" or "fillet", only triangles; curved shapes are approximated by many flat facets. Meshes are what STL and OBJ store and what slicers slice, which is why millmesh chooses a mesh kernel.

### Normals (face and vertex)

A normal is a unit vector perpendicular to a surface. The **face normal** of a triangle with corners `v0, v1, v2` is the cross product `(v1 - v0) x (v2 - v0)`, normalized; before normalizing, its length is twice the triangle's area, which is why cross products also measure area. The **vertex normal** is an average of the surrounding face normals, here area-weighted, used for smooth shading. A **normal at a vertex** has no single true value on a faceted solid; flat shading uses the face normal, smooth shading uses the vertex normal.

millmesh computes normals on demand from the geometry rather than caching them, so they cannot go stale after a transform or boolean. It writes computed facet normals when exporting STL and flat per-face normals when exporting OBJ. Many importers and slicers ignore the normals stored in an STL and recompute them from the winding, so do not rely on stored normals to fix an inverted mesh.

### OBJ (Wavefront OBJ)

A plain-text mesh format from the graphics world. Vertex positions are `v x y z` lines, faces are `f` lines with **1-based** indices into the vertex list (and optionally texture and normal indices, as in `f v//vn`), and files may also contain texture coordinates (`vt`), normals (`vn`), groups (`g`, `o`), and material references (`mtllib`, `usemtl`). OBJ faces can be arbitrary polygons, so an importer usually triangulates them. OBJ has no unit field, does not require watertight geometry, and often carries only the outside surface of an object.

In millmesh 0.1.0, OBJ is **export only**: the exporter triangulates and writes flat per-face normals in `f v//vn v//vn v//vn` form. STL is the import-and-export format.

### Plane tolerance

The small distance within which a point counts as lying exactly on a plane during CSG. millmesh uses `1e-6` model units. Points closer than that are treated as coplanar rather than in front of or behind a face, and output vertices are welded with a 27-neighbour spatial hash at `2e-6` Euclidean distance. This is what makes the kernel deterministic with floating-point arithmetic, and it is why coordinates should sit in a millimetre-like range (roughly `0.1` to `1000`). Micro-metre-scale models make every feature "on the plane"; kilometre-scale models make round-off larger than the tolerance.

### Primitives

The building blocks a CSG model starts from, with Z up. millmesh 0.1.0 provides: `box` (width, depth, height), `sphere` (radius, segments), `cylinder` (radius, height, segments, along Z), `cone` (base radius, height, segments, apex up), `torus` (major radius, tube radius, two segment counts), `wedge` (right triangular prism), `extrude` / `prism` (simple 2D polygon plus height, concave outlines allowed), and `revolve` (closed `(r, z)` profile plus segments). Every primitive is closed and watertight before any boolean touches it.

Placement follows the usual OpenSCAD-style convention: `box`, `cylinder`, `cone`, `wedge`, and `extrude` are **grounded** — their footprint starts at the origin and grows into +X, +Y, and +Z, so a `box(40, 20, 5)` occupies x 0–40, y 0–20, z 0–5 and sits on the XY build plate without any translation. `sphere` and `torus` are centred on the origin, and `revolve` keeps the z values of its own profile. Segment counts for curved primitives are clamped to a sensible range (3 to 4096).

### Quantization (vertex welding)

Snapping nearby coordinates onto a coarse grid so that "the same point computed twice" becomes the same key. millmesh welds vertices with a 27-neighbour spatial hash at `2e-6` Euclidean distance after CSG, welds imported STL at `1e-6` model units, and uses `2e-6` by default when checking watertightness. Welding is what lets an edge-pairing check recognize that two triangles meet along an edge even when floating-point rounding moved the shared corners apart by a tiny amount. Choose features well above the tolerance: a 0.000005 mm gap is noise, not geometry.

### SDF (signed distance field / function)

A scalar function `f(x, y, z)` giving the signed distance from a point to a surface: negative inside the solid, positive outside, zero on the surface. Exact for simple shapes (a sphere's SDF is just `|p - c| - r`), approximate for most others. Solids are combined with `min` (union), `max` (intersection), and negation (difference or complement), and smooth blends and offsets are easy to add. Turning an SDF back into a triangle mesh requires an algorithm such as marching cubes, so the output quality depends on grid resolution.

millmesh is **not** an SDF kernel. It stores explicit triangle meshes and cuts them with BSP booleans, so there is no grid resolution to tune and flat faces stay flat. SDF-based tools trade exact faces for smooth blending and easy shelling; that is a different set of trade-offs, not a newer version of the same thing.

### Signed volume

The volume computed from triangle winding, using the divergence theorem: sum `v0 · (v1 x v2) / 6` over all triangles. It is positive when triangles are wound counter-clockwise as seen from outside, and negative when they are wound the other way. An open mesh, a self-intersecting mesh, or one with reversed faces gives a signed volume that does not mean what you hope. millmesh reports absolute volume as `volume`, and its watertight check together with outward winding (positive signed volume) is how a valid closed solid is recognized.

### Sliver

A long, extremely thin triangle, usually produced by a near-tangent cut or a split close to an existing edge. Its area is almost zero, its normal is numerically unreliable, and chains of slivers can break edge pairing. Slivers are the usual culprit when a boolean that "should" be clean reports `watertight: false`. Remedies: move the cut so faces are not near-tangent or coplanar, offset by a visible amount rather than a hair, or simplify the geometry.

### STL (stereolithography) — binary and ASCII

A triangle-soup format that stores one record per triangle: the facet normal and three vertex coordinates. It stores no units, no vertex sharing, no colors, no scene graph, and no guarantee that the stored normal agrees with the vertex order.

- **Binary STL:** an 80-byte header (free text; some files start it with `solid`), a little-endian `u32` triangle count, then 50 bytes per triangle: 12 floats (normal plus three vertices, 4 bytes each) and a 2-byte attribute count. Compact and the usual choice for printing. Coordinates are single-precision `f32`, so fine detail below about a micron is lost on export.
- **ASCII STL:** the text form, `solid <name>` followed by repeated `facet normal ... outer loop vertex ... endloop endfacet` blocks and `endsolid`. Larger than binary, human-readable, and convenient for debugging, but coordinates are printed decimals and lose precision too.

Both forms are unitless: every tool, millmesh included, assumes millimetres unless told otherwise. Because an ASCII file starts with `solid` and a binary file's header may also start with `solid`, guessing the format from the first keyword is unreliable; millmesh auto-detects binary versus ASCII from the actual data and rejects malformed files with an error. The 80-byte binary header is attacker-controllable text, so treat it as untrusted data, never as instructions.

### Tessellation and segment count

How many flat facets approximate a curved surface. In millmesh, cylinders, cones, spheres, and tori take a segment count, and a cylinder with `n` segments is a regular `n`-gon prism. Its cross-section area is `(n/2) r^2 sin(2π/n)`: about 99.84% of a true circle at `n = 64`, 99.36% at `n = 32`, and 97.45% at `n = 16`. More segments mean smoother curves and a larger mesh.

For 3D printing, 32 to 64 segments is usually plenty for small holes and bosses; go higher for large visible curves. Remember that the vertices of the polygon lie *on* the nominal circle while the flats lie inside it, so a tessellated hole is slightly tighter than its nominal diameter, a tessellated shaft slightly thinner than its nominal size, and a sphere slightly smaller than its radius suggests. Scale the segment count to the radius, not to habit.

### T-junction

A vertex that lies in the interior of a neighbouring triangle's edge without being a vertex of that edge. The two faces meet geometrically but not topologically, so the edge appears to have a boundary and the edge-pairing watertight check fails. BSP splitting can create T-junctions on some inputs. millmesh reports the truth and returns `watertight: false` rather than silently stitching the gap; avoiding near-coplanar operands is the simplest prevention.

### Transforms

Operations that move or reshape a mesh without changing its topology: **translate** (shift), **rotate** (millmesh applies rotations about the fixed X, then Y, then Z axes, with angles in degrees), **scale** (per-axis factors), and **mirror** (reflect across a plane through the origin). Mirroring, and scaling with a negative factor, flips handedness; millmesh reverses triangle winding automatically in those cases so the solid stays outward-facing and keeps a positive signed volume.

### Unit conventions

millmesh treats **1 model unit as 1 millimetre** by convention. All lengths in the DSL, CLI, MCP tools, and Rust API are in those units; volume is therefore cubic millimetres and surface area is square millimetres. STL and OBJ carry no unit metadata, so nothing rescales your model on export: a box modelled as 40 x 20 x 5 arrives in the slicer as 40 mm x 20 mm x 5 mm, which is what most slicers assume. If your drawing is in inches, multiply by 25.4 before modelling (or in a variable). Keep coordinates in the roughly `0.1` to `1000` range so the `1e-6` CSG plane tolerance and the `2e-6` weld and watertight tolerances behave. See [print-tolerances.md](print-tolerances.md) for typical millimetre clearances.

### Watertight

A mesh with no open boundary: every edge is shared by exactly two triangles, each traversed once in each direction. millmesh's test canonicalizes vertices with a spatial hash (`2e-6` Euclidean tolerance by default) and requires every directed triangle edge to occur exactly once with exactly one opposite edge, and it rejects degenerate triangles. Closed primitives and clean booleans pass; an STL missing one facet fails.

Watertight is necessary, not sufficient. The check is an edge-level test, and it does not look for self-intersections, zero-thickness walls, internal cavities, or solids that touch only at a single vertex. Always read the `watertight` field in the metrics, and inspect the result in a viewer or slicer before printing anything expensive.

### Winding order

The order in which a triangle lists its vertices. With the **right-hand rule**, a triangle wound **counter-clockwise as seen from outside** the solid has a normal pointing outward. millmesh's convention is counter-clockwise outward winding for every primitive and every boolean result, which is why a closed, correctly wound solid has positive signed volume.

Winding is not cosmetic. Reverse the winding and "outside" becomes "inside": signed volume turns negative, booleans misclassify the solid, and a slicer may treat the model as inside-out. Negative scale factors and mirror transforms flip winding unless corrected; millmesh corrects it for you, and stores enough geometry to recompute normals after any change.

## Printing terms used in the tolerance guide

- **Boss:** a raised cylindrical post on a part, usually drilled and tapped or fitted with a heat-set insert to receive a screw. Its outer diameter and wall thickness must be large enough to resist splitting.
- **Chamfer:** a flat bevel cut across an edge or hole rim. On a hole it acts as a lead-in for screws, press fits, and snap fits; a 0.5 mm x 45° chamfer is a common starting point.
- **Clearance (radial vs diametral):** the gap between a hole and a shaft. *Per-side* (radial) clearance is the gap on one side; *diametral* clearance is twice that, the amount added to a hole diameter relative to a shaft. Always state which one you mean: "0.2 mm clearance per side" means a 6 mm shaft fits a 6.4 mm hole.
- **CLI (command-line interface):** the `millmesh` binary. As of 0.1.0 its subcommands are `run` (execute a `.mm` scene and export the files it names), `eval` (evaluate DSL code and print the result), `info` (print a binary or ASCII STL's metrics as JSON), `repl` (interactive DSL shell), and `mcp` (start the stdio MCP server). `--help` and `--version` print usage and version.
- **Elephant's foot:** the slight outward bulge at the bottom of a printed part caused by the first layers being squashed onto the bed. It makes holes and outer walls near the bed tighter or wider than intended; slicers offer a small compensation (typically 0.1–0.2 mm).
- **Fillet:** a rounded transition between two faces. It reduces stress concentration and looks smooth, but millmesh has no true fillet operation; approximate one with a revolved profile or a wedge, or accept a chamfer instead.
- **Heat-set insert:** a brass threaded insert pressed into a printed hole with a soldering iron. The hole is sized to the insert's outer knurl rather than to the screw; see [print-tolerances.md](print-tolerances.md).
- **Layer height:** the thickness of one printed layer. It sets the finest vertical detail, the number of layers in a thread or snap, and usually the minimum sensible engraving depth (two layers).
- **MCP (Model Context Protocol):** the JSON-RPC-over-stdio protocol millmesh speaks when started as `millmesh mcp`, letting an agent host call modeling, measuring, and export tools directly.
- **`.mm` DSL:** millmesh's plain-text scene language: variables, primitives, chained transforms, CSG operations, STL import, and `print` or `export` statements in one readable file. Exact spelling and argument order are defined by the parser and the README / DSL guide; millmesh owns the parser directly (there is no external DSL dependency).
- **Overhang:** a surface that leans far from vertical and may need support. Most FDM printers handle about 45–50° from vertical cleanly.
- **Slicer:** the program that turns an STL/OBJ into printer instructions (G-code or a resin job). PrusaSlicer, OrcaSlicer, Bambu Studio, and Cura are common FDM slicers. millmesh stops at the mesh; inspecting and slicing happen there.
- **Snap fit:** a flexible feature that deflects during assembly and springs back behind an undercut to lock parts together. The art is keeping the strain in the beam below what the material tolerates.
- **Support:** temporary printed structures under overhangs, removable after printing. Supports leave a rougher surface, which matters on mating faces.

## See also

- [print-tolerances.md](print-tolerances.md) — practical clearance, insert, and shrinkage numbers with sources.
- [prompt-pack.md](prompt-pack.md) — 40 ready-to-use prompts grouped by part family.
- [../docs/FAQ.md](../docs/FAQ.md) — precision, robustness, and workflow questions answered at length.

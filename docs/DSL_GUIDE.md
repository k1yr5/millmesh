# The `.mm` DSL — A Tutorial

`.mm` files are millmesh's plain-text scene language. One file holds your
dimensions, the solid built from them, the export path, and the check you want
printed back. It is deliberately small: **variables, primitives, chaining,
transforms, CSG, `export`, and `print`**. No loops, user-defined functions,
conditionals, or constraint solver in v0.1.

> **About the syntax in this guide.** Exact function spelling and argument order
> are defined by the parser and tests in `src/` and `tests/` and by the
> repository README. This tutorial uses the canonical surface described there:
> `name = expr`, method chaining with `.translate(...)`, `.difference(...)`,
> and top-level `export(model, "file.stl")` / `print(model)` statements. If a
> snippet here ever disagrees with the code or README, the code and README win;
> check `millmesh --help`, the examples in `examples/`, and the tests, and
> adjust the spelling accordingly. The concepts below do not change.

**Conventions to burn in now**

- **Z is up.** 
- **1 model unit = 1 millimetre.** Volumes come back in mm³, areas in mm².
- **Every primitive is centred on the origin** (except `revolve`, which keeps
  its profile's own Z values). A `box(40, 20, 5)` spans X `-20…20`, Y `-10…10`,
  Z `-2.5…2.5`. Translate it up by `2.5` to sit on the build plate.
- **Angles are degrees.** Rotations apply about the fixed X, then Y, then Z
  axes, in the order you call them.
- **Chaining returns a new solid.** `a.translate(...)` does not modify `a`.

---

## 1. Your first scene

Create `hello.mm`:

```mm
// hello.mm — a 40 x 20 x 5 mm plate with one 6 mm hole
width  = 40
depth  = 20
height = 5
hole_r = 3

plate = box(width, depth, height).translate(0, 0, height / 2)
hole  = cylinder(hole_r, height + 4, 32).translate(0, 0, height / 2)
part  = plate.difference(hole)

print(part)
export(part, "hello.stl")
```

Run it with the CLI (the scene's own `print` and `export` statements do the
work):

```bash
millmesh run hello.mm
```

What happens, line by line:

1. `width = 40` binds a number. Variables can be numbers or meshes, and you can
   use them anywhere a literal would go.
2. `box(width, depth, height)` builds a closed box centred on the origin.
   `.translate(0, 0, height / 2)` moves it up so its bottom sits at `z = 0`.
3. `cylinder(...)` builds a 32-sided prism along Z, 4 mm taller than the plate
   (overshoot — see [section 5](#5-csg-booleans)), and places it in the middle.
4. `.difference(hole)` removes the cylinder from the plate.
5. `print(part)` emits the metrics as JSON; `export(part, "hello.stl")` writes a
   binary STL next to the scene.

Expected metrics for this scene (analytic values, so exact up to the 32-gon
approximation):

| Metric | Approximate value |
|---|---|
| `volume` | ≈ `3859.5` mm³ (plate 4000 minus hole ≈ 140.5) |
| `surface_area` | ≈ `2238` mm² |
| `watertight` | `true` |
| `bounding_box.size` | `[40, 20, 5]` |
| `triangles` | more than 124 (the 32-gon prism alone has 124; BSP splitting adds faces) — read the printed number |

`hello.stl` is a binary STL in millimetres: loading it in a slicer gives a
40 × 20 × 5 mm plate.

---

## 2. Variables and arithmetic

```mm
// Numbers: ints or decimals, unary minus allowed
clearance = 0.25
hole_d    = 4.2
hole_r    = hole_d / 2 + clearance       // 2.35
wall      = 2.5
size      = 80 * 0.8 - 2 * wall          // 59.0

// Meshes live in variables too
body = box(size, size, wall)
```

- Comments start with `//` and run to the end of the line.
- Operators: `+`, `-`, `*`, `/`, unary `-`, and parentheses. They follow normal
  precedence (`*` and `/` before `+` and `-`).
- A variable can be reassigned; later lines see the new value.
- **Derive, don't duplicate.** Put every number you might tweak at the top, then
  express the rest as formulas. A reviewer can change `wall` once and trust the
  whole model.
- Names are plain identifiers. Pick descriptive ones (`hole_r`, not `x2`).

What v0.1 does **not** have: loops, `if`, user-defined functions, arrays other
than coordinate lists inside `extrude`/`revolve`, string variables, and units
annotations. If you need six holes, write six cutters or build one cutter
expression and repeat the chain; if you need a family of parts, generate `.mm`
files from your own script.

---

## 3. Primitives

Every primitive below returns a closed, watertight, outward-wound mesh.
Dimension arguments must be positive finite numbers; segment counts must be
integers between `3` and `4096`.

| Constructor | Shape | Notes |
|---|---|---|
| `box(w, d, h)` | Rectangular box | `w` along X, `d` along Y, `h` along Z; centred on the origin; 12 triangles |
| `sphere(r, segments)` | UV sphere | `segments` meridians; latitude bands = `max(2, segments / 2)`; centred on the origin |
| `cylinder(r, h, segments)` | Regular `segments`-gon prism along Z | Centred on the origin; axis along Z. A 32–64 segment count covers most printed holes |
| `cone(r, h, segments)` | Cone along Z | Base radius `r` at `z = -h/2`, apex at `z = +h/2` |
| `torus(major_r, minor_r, seg_major, seg_minor)` | Ring around the Z axis | `major_r` = ring radius, `minor_r` = tube radius |
| `wedge(w, d, h)` | Right triangular prism | Footprint `w` × `d`, height `h`; full height at `y = -d/2`, zero at `y = +d/2`; volume `w·d·h/2` |
| `extrude([[x, y], …], height)` | Prism from a simple 2D polygon | Polygon in XY, extruded along Z and centred at `z = 0`; CCW vertex order; concave polygons OK (ear clipping); alias: `prism` |
| `revolve([[r, z], …], segments)` | Solid of revolution around Z | Closed profile in the `(r, z)` half-plane; keeps the profile's own `z` values; points with `r = 0` collapse onto the axis (good for a closed floor) |

Examples:

```mm
// A 64-segment cylinder, 30 mm across and 10 mm tall, standing on z = 0
puck = cylinder(15, 10, 64).translate(0, 0, 5)

// An L-shaped profile in XY, 8 mm wide (before rotation)
l_profile = [[0, 0], [30, 0], [30, 5], [5, 5], [5, 25], [0, 25]]
rail = extrude(l_profile, 8)

// A small ring: outer cylinder minus inner cylinder
ring = cylinder(12, 6, 48).difference(cylinder(8, 10, 48))
```

**Segment counts are a quality/speed dial.** A 64-segment cylinder has about
99.84% of a true circle's cross-section; 32 segments give about 99.36%; 16 give
about 97.5%. Use 48–96 for large visible curves, 24–32 for screw holes, and
avoid 256+ unless you truly need it — every extra facet costs CSG time and STL
size.

**Polygon lists for `extrude`:** vertices go counter-clockwise when viewed from
`+Z`, must be simple (no self-intersections), and should not repeat the first
point at the end. `extrude(profile, 72).translate(0, 0, 36)` puts a 72 mm tall
extrusion on the build plate.

---

## 4. Chaining and transforms

Transforms are methods you chain onto any solid. Each call returns a new mesh.

| Method | Effect |
|---|---|
| `.translate(tx, ty, tz)` | Shift by `(tx, ty, tz)` |
| `.rotate(rx, ry, rz)` | Rotate `rx`, `ry`, `rz` degrees about the fixed world X, then Y, then Z axes |
| `.scale(sx, sy, sz)` | Scale about the origin; factors must be finite and non-zero; a negative factor (odd number of them) mirrors |
| `.mirror(nx, ny, nz)` | Reflect across the plane through the origin with normal `(nx, ny, nz)`; the normal must be non-zero |

Two things beginners trip on:

1. **Primitives are centred.** To stand a box of height `h` on the build plate,
   translate it up by `h / 2`. To drill a hole through its middle, centre the
   cutter at the same `z`.
2. **Order matters.** `.translate(10, 0, 0).rotate(0, 0, 90)` moves first, then
   spins around the world origin, landing at `(0, 10, 0)`.
   `.rotate(0, 0, 90).translate(10, 0, 0)` spins first, then moves, landing at
   `(10, 0, 0)`.

Rotation direction example: to lay a Z-axis cylinder along X, call
`.rotate(0, 90, 0)`; to lay it along Y, call `.rotate(90, 0, 0)`. For any
rotation you don't use, pass `0`.

**Mirroring and negative scale are handled for you.** Reflecting a solid flips
its handedness; millmesh reverses triangle winding automatically so the mirrored
part still has outward normals and positive volume.

---

## 5. CSG booleans

Three methods, all returning a new mesh:

| Call | Meaning |
|---|---|
| `a.union(b)` | Everything in `a` or `b` |
| `a.difference(b)` | Everything in `a` that is not in `b` (the cutter is `b`) |
| `a.intersection(b)` | Everything in both `a` and `b` |

```mm
// Block with a pocket, a through-hole, and a rounded-off look is NOT available:
// no fillets in v0.1 — combine flat primitives instead.
block  = box(40, 30, 12).translate(0, 0, 6)
pocket = box(24, 14, 8).translate(0, 0, 10)            // opens through the top (z=12)
hole   = cylinder(3, 20, 32).translate(12, 0, 6)        // 20 mm cutter through 12 mm block
part   = block.difference(pocket).difference(hole)
```

### Rules that keep booleans clean

millmesh uses BSP-tree booleans with a `1e-6` plane/weld tolerance. It is
reliable when operands overlap cleanly and fails in predictable ways when they
don't. Four habits prevent almost every failure:

1. **Overshoot cutters.** Make every cutting cylinder or box longer than the
   material it passes through — 2 mm longer per side is plenty. Never let a
   cutter's end cap sit exactly flush with a face of the part.
2. **Overlap unions; don't kiss.** Solids you union should interpenetrate by at
   least `0.5–1 mm`. Two boxes sharing only a face are a coin flip.
3. **Avoid exact tangency.** A hole whose edge is exactly tangent to a wall, or
   a boss exactly flush with a side, invites slivers. Move it `0.1 mm` or change
   the radius.
4. **Stay millimetre-scaled.** Features roughly `0.1–1000` mm. Not micrometres,
   not kilometres.

A useful pattern is an `eps` variable for overshoot and clearance:

```mm
eps = 1
slot = box(6, 20 + 2 * eps, 10 + 2 * eps).translate(0, 0, 6)
```

### Check every result

`print(part)` is not decoration. After any boolean, read:

- `watertight` — must be `true` for a printable solid.
- `volume` — positive, and in the range you predicted from the primitives.
- `bounding_box` — matches your intended extents.
- `triangles` — if it exploded unexpectedly, your boolean probably went wrong.

If `watertight` is `false`, see [FAQ question 11](FAQ.md#11-my-boolean-result-has-artifacts-or-watertightfalse-what-now)
for the checklist (overshoot, tangency, scale, slivers, T-junctions).

An `intersection` of two solids that don't overlap returns an **empty mesh**;
that is a valid result, not an error. Booleans on empty or zero-volume operands
return an error.

---

## 6. `print` and `export`

Two statement forms end a scene:

```mm
print(part)                    // metrics as JSON on stdout
export(part, "bracket.stl")    // write a mesh file
```

### `print(model)`

Evaluates the solid and prints its metrics as JSON. The fields are the same ones
the library's `Metrics` type produces:

```json
{
  "volume": 3859.5,
  "surface_area": 2237.9,
  "triangles": 148,
  "vertices": 74,
  "watertight": true,
  "bounding_box": {
    "min": [-20.0, -10.0, 0.0],
    "max": [20.0, 10.0, 5.0],
    "size": [40.0, 20.0, 5.0]
  }
}
```

(The numbers for `hello.mm` are reasonableness checks, not a byte-for-byte
transcript; `triangles` and `vertices` depend on how the BSP splits faces. Run
the scene and trust your own output.)

You can `print` intermediate solids too — put `print(stage1)` right after a
tricky difference to see which step broke.

### `export(model, "path")`

- `.stl` writes **binary STL** — compact, `f32` coordinates, millimetre values
  unchanged.
- `.obj` writes **Wavefront OBJ** with flat per-face normals.
- ASCII STL export is available through the library/CLI (see the README);
  binary STL is the right default for printing.

Exports happen in statement order. Put `export` last so a failed `print` or
failed intermediate step never gets followed by a misleading export. STL is
unitless on disk; millmesh never rescales, so what you model in millimetres is
what the slicer receives in millimetres.

---

## 7. Putting it together: a drilled plate

```mm
// plate.mm — 50 x 30 x 6 mm plate with a 16 mm centre bore and four M4 holes
w        = 50
d        = 30
t        = 6
bore_r   = 8
hole_r   = 2.25            // 4.5 mm clearance for M4
inset    = 7
seg_big  = 48
seg_small = 24
over     = 4               // cutter overshoot in mm

// Plate sits on z = 0
plate = box(w, d, t).translate(0, 0, t / 2)

// Cutters are longer than the plate by `over` and centred at mid-height
bore = cylinder(bore_r, t + over, seg_big).translate(0, 0, t / 2)

hx = w / 2 - inset         // 18
hy = d / 2 - inset         // 8
h1 = cylinder(hole_r, t + over, seg_small).translate( hx,  hy, t / 2)
h2 = cylinder(hole_r, t + over, seg_small).translate(-hx,  hy, t / 2)
h3 = cylinder(hole_r, t + over, seg_small).translate( hx, -hy, t / 2)
h4 = cylinder(hole_r, t + over, seg_small).translate(-hx, -hy, t / 2)

part = plate.difference(bore).difference(h1).difference(h2).difference(h3).difference(h4)

print(part)
export(part, "plate.stl")
```

Expected results (analytic, approximate):

| Metric | Expected |
|---|---|
| `volume` | ≈ `7419.7` mm³ — plate `9000` minus bore `≈ 1202.9` and four holes `≈ 377.4` |
| `surface_area` | ≈ `4073` mm² |
| `watertight` | `true` |
| `bounding_box.size` | `[50, 30, 6]` mm |
| Export | `plate.stl`, binary STL, 6 mm thick, four corner holes and one centre bore |

---

## 8. Common errors and how to read them

Errors name the operation and the problem. Typical messages and fixes:

| What you see | Likely cause | Fix |
|---|---|---|
| Unknown variable / name | Typo, or used before assignment | Define it above first use; names are case-sensitive |
| Wrong number of arguments | Missing or extra primitive/transform argument | Compare with the tables above; this guide's "syntax source of truth" note applies |
| "must be a positive finite number" | Zero or negative dimension or radius | Use a positive value; for scaling use `.scale` |
| "segments must be between 3 and 4096" | Non-integer, missing, or out-of-range segment count | Pass an integer like `32` |
| "scale factors must be non-zero" | A zero scale factor | Use `.mirror` for reflection or a tiny non-zero factor |
| "must be non-zero" for mirror normal | `.mirror(0, 0, 0)` | Give a real normal, e.g. `.mirror(1, 0, 0)` |
| Boolean error about empty / degenerate operand | Operand was an empty mesh or a zero-thickness sheet | Check earlier steps with `print(stage)` |
| `watertight: false` | Geometry problem in CSG, not a typo | Overshoot cutters, remove tangencies, lower segments, keep mm scale |
| Division by zero | Literal zero or variable that evaluated to zero | Guard the formula in your parameter block |
| Export fails | Directory does not exist / permission | Export to an existing folder, or create it first |

**Debugging strategy:** bisect the scene. `print` after each stage, confirm
volume and watertightness at every step, then add the next boolean. A failure
that appears at step 4 is almost always caused by step 4's operands, not by
step 1.

---

## 9. Style guide for agent-written `.mm` files

- **Header comment:** file name, one-line purpose, units assumption (`mm`).
- **Parameter block first:** every free dimension as a named variable at the
  top, with short trailing comments for non-obvious ones (`// M4 clearance`).
- **Derived dimensions next:** `hx = w / 2 - inset`, `cut_h = t + 2 * eps`.
- **Build sub-solids, then combine:** name them (`plate`, `bore`, `part`)
  instead of writing one giant chained expression. Named stages are printable
  and reviewable.
- **Cutters last, with `+ eps`:** never reuse the part's exact height for a
  through-cutter.
- **`print(part)` before `export(...)`:** verify, then write the file.
- **Keep it small:** one part per file. For assemblies, use one `.mm` per
  printable part plus a comment describing how they fit.
- **Generate, don't loop:** v0.1 has no loops. If you need a 5 × 5 hole grid,
  generate the `.mm` text from your own program or write the lines out — 25
  chained `.difference(...)` calls work.

---

## 10. Using the scene from CLI, MCP, and Rust

- **CLI:** evaluate a scene (which runs its `print`/`export` statements) with
  `millmesh run scene.mm`; see the README for flags for measuring, exporting,
  or starting the MCP server (`millmesh mcp`).
- **MCP:** the agent host calls millmesh tools over stdio; the same `.mm` source
  can be evaluated, measured, and exported through structured JSON tool calls.
  Metrics and errors come back as JSON instead of terminal text.
- **Rust:** the `.mm` parser and the geometry kernel are part of the
  `millmesh` crate; the primitive, CSG, transform, and I/O functions listed in
  the tables above mirror the Rust API (`make_box`, `union`, `difference`,
  `translated`, `metrics`, `export_stl_binary`, …). Use whichever layer fits
  your host — the DSL is just a thin, readable front end.

---

## 11. Pocket reference

```mm
// --- values
a = 10
b = a * 2 + 0.5

// --- primitives (centred on origin, Z up, millimetres)
box(w, d, h)
sphere(r, segments)
cylinder(r, h, segments)
cone(r, h, segments)
torus(major_r, minor_r, seg_major, seg_minor)
wedge(w, d, h)
extrude([[x, y], ...], height)        // alias: prism
revolve([[r, z], ...], segments)

// --- transforms (chainable, degrees for rotation)
solid.translate(tx, ty, tz)
solid.rotate(rx, ry, rz)              // fixed X, then Y, then Z
solid.scale(sx, sy, sz)
solid.mirror(nx, ny, nz)

// --- CSG
a.union(b)
a.difference(b)
a.intersection(b)

// --- output
print(solid)
export(solid, "part.stl")             // .stl binary, or .obj
```

**Remember:** newline- or semicolon-separated statements, `//` comments,
millimetres, Z up, overshoot cutters, `print` before `export`, and treat the
parser/README as the final authority on exact spelling.

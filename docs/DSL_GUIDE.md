# The `.mm` DSL — A Tutorial

`.mm` files are millmesh's plain-text scene language. One file holds your
dimensions, the solid built from them, the export paths, and the checks you
want printed back. It is deliberately small: **variables, arithmetic,
primitives, chaining, transforms, CSG, `export`, `import`, and `print`**. There
are no loops, user-defined functions, conditionals, or constraint solver in
v0.1.

Every `mm` code block in this guide is a complete, runnable program. Save it as
`hello.mm` (or any name) and run:

```bash
millmesh run hello.mm --out out
```

Run it from the folder containing the scene, or pass the path. Exports resolve
against `--out` (default: the current directory); `--out` directories and
nested export folders are created automatically. On Windows the binary is
`millmesh.exe`.

**Conventions to burn in now**

- **Z is up, units are millimetres.** Volumes come back in mm³, areas in mm².
- **Placement:**
  - `box`, `cylinder`, `cone`, `wedge` and `extrude`/`prism` are **grounded at
    the origin**: they grow into `+X`, `+Y`, `+Z`.
    - `box(w, d, h)` spans `x = 0…w`, `y = 0…d`, `z = 0…h`.
    - `cylinder(r, h)` and `cone(r, h)` are centred on the Z axis and span
      `z = 0…h`.
    - `wedge(w, d, h)` spans `x = 0…w`, `y = 0…d`, `z = 0…h`, with full height
      at `y = 0` tapering to zero height at `y = d`.
    - `extrude(polygon, height)` keeps the polygon's XY coordinates and spans
      `z = 0…height`.
  - `sphere(r)` and `torus(R, r)` are **centred on the origin**.
  - `revolve(profile, segments)` rotates a closed `(r, z)` profile around the Z
    axis and keeps the profile's own z values (`r = 0` collapses onto the axis).
- **Angles are degrees.** `.rotate(rx, ry, rz)` applies X, then Y, then Z about
  the fixed world axes.
- **Chaining returns a new solid.** `a.translate(...)` does not modify `a`.
- **Semicolons separate statements.** Newlines are ordinary whitespace. A
  trailing semicolon on the final statement is optional; the empty statements
  from extra `;` are ignored.
- **Comments:** `// line`, `# line`, and nested `/* block */`.
- **Encoding:** UTF-8. A leading UTF-8 byte-order mark (BOM) is accepted and
  stripped, so files saved by Windows editors and PowerShell 5.1 work.

---

## 1. Your first scene

Create `hello.mm`:

```mm
// hello.mm — a 40 x 20 x 5 mm plate with one 6 mm hole
width  = 40;
depth  = 20;
height = 5;
hole_r = 3;

plate = box(width, depth, height);                                         // x 0..40, y 0..20, z 0..5
hole  = cylinder(hole_r, height + 4, 32).translate(width / 2, depth / 2, -2); // z -2..7, overshoots 2 mm each side
part  = plate.difference(hole);                                            // .sub(hole) works too

print(part);
export(part, "hello.stl");
```

Run `millmesh run hello.mm --out out`. What happens, line by line:

1. `width = 40;` binds a number. Variables can hold numbers, strings, booleans,
   lists, or meshes, and you can use them anywhere a literal would go.
2. `box(width, depth, height)` builds a closed box grounded at the origin:
   `x = 0…40`, `y = 0…20`, `z = 0…5`. No half-height translate is needed.
3. `cylinder(hole_r, height + 4, 32)` builds a 32-sided cutter, 9 mm long, from
   `z = 0…9`. Translating it to `(width / 2, depth / 2, -2)` centres it at
   `x = 20, y = 10` and makes it span `z = -2…7`, overshooting the 5 mm plate
   by 2 mm on both sides. The extra length is what keeps the boolean clean.
4. `.difference(hole)` removes the cylinder from the plate (`.sub(hole)` is an
   alias). The part is closed and sits on `z = 0`.
5. `print(part);` emits a compact metrics JSON object on stdout.
   `export(part, "hello.stl");` writes a binary STL to `out/hello.stl`; `run`
   prints an `exported ...` line for the file.

Measured output for this scene (release binary, Windows x86_64):

```json
{"volume":3859.534968148387,"surface_area":2237.91044197573,"triangles":484,"vertices":242,"watertight":true,"bounding_box":{"min":[0,0,0],"max":[40,20,5],"size":[40,20,5]}}
```

| Metric | Value | Notes |
|---|---|---|
| `volume` | `3859.535` mm³ | plate 4,000 minus a 32-gon hole of `r = 3`, depth 5 (≈ 140.47) |
| `surface_area` | `2237.910` mm² | flat faces minus hole circles plus the hole wall |
| `watertight` | `true` | closed solid, every edge pairs with an opposite edge |
| `bounding_box.size` | `[40, 20, 5]` mm | `min` is `[0, 0, 0]`, sitting on the build plate |
| `triangles` / `vertices` | 484 / 242 | BSP splitting adds faces around the cut |
| `hello.stl` | 24,284 bytes | binary STL (`84 + 50 × 484`) |

BSP triangle counts are implementation details and can change between
versions; volume, area, bounding box, and watertightness are the stable checks.

---

## 2. Variables, values, and arithmetic

```mm
// values.mm — variables and arithmetic
clearance = 0.25;
hole_d    = 4.2;
hole_r    = hole_d / 2 + clearance;       // 2.35
wall      = 2.5;
size      = 80 * 0.8 - 2 * wall;          // 59
flag      = true;
label     = "M4 clearance";
points    = [[0, 0], [10, 0], [10, 5], [0, 5]];

print(size, hole_r);
print(flag, label, points);
```

Values: numbers (floating point), strings (`"..."`), booleans (`true`,
`false`), meshes, nested lists (used by `extrude` and `revolve`), and `nil`
(the result of `print`, `export`, and assignments in some contexts).

- Operators: `+`, `-`, `*`, `/`, `%`, unary `+`/`-`, and parentheses. `*`, `/`,
  and `%` bind tighter than `+` and `-`; equal precedence is left-associative.
- Comparisons (`>`, `<`, `==`), logical operators, string concatenation, and
  indexing are **not** part of v0.1. Arithmetic requires numbers; a mesh or
  string operand is a runtime error.
- Division or modulo by zero is an error (`division by zero`, `modulo by zero`).
- A variable can be reassigned; later statements see the new value. Names are
  case-sensitive identifiers (`[A-Za-z_][A-Za-z0-9_]*`).
- String escapes: `\n`, `\t`, `\r`, `\\`, `\"`, `\'`, `\/`, `\0`, and `\uXXXX`.
- Comments: `//` and `#` run to end of line. `/* ... */` block comments nest,
  and an unterminated block comment is an error.
- No loops, `if`, user-defined functions, or arrays-as-data-structures beyond
  list literals. Vectors for `extrude`/`revolve` are built from `[x, y]` or
  `[r, z]` list literals.

**Derive, don't duplicate.** Put every number you might tweak at the top, then
express the rest as formulas. A reviewer can change `wall` once and trust the
whole model.

---

## 3. Primitives

| Constructor | Shape | Defaults & placement |
|---|---|---|
| `box(w, d, h)` | Rectangular box | `x = 0…w`, `y = 0…d`, `z = 0…h`; 8 vertices, 12 triangles |
| `sphere(r, segments)` | UV sphere centred on the origin | `segments` optional, default `24`; latitude bands = `max(2, segments / 2)`; `sphere(5, 24)` has 528 triangles, `sphere(5, 8)` has 48 |
| `cylinder(r, h, segments)` | Regular `segments`-gon prism along Z | `segments` optional, default `24`; centred on the Z axis, `z = 0…h`; `4 × segments` triangles |
| `cone(r, h, segments)` | Cone along Z | `segments` optional, default `24`; base radius `r` at `z = 0`, apex at `z = h`; `2 × segments` triangles |
| `torus(major_r, minor_r, seg_major, seg_minor)` | Ring around the Z axis, centred on the origin | segments optional, defaults `32` and `16`; `major_r` = ring radius, `minor_r` = tube radius; `2 × seg_major × seg_minor` triangles |
| `wedge(w, d, h)` | Right triangular prism | Grounded: `x = 0…w`, `y = 0…d`, `z = 0…h`; full height at `y = 0`, zero height at `y = d`; volume `w·d·h / 2`; 8 triangles |
| `extrude([[x, y], …], height)` | Prism from a simple 2D polygon | Polygon in XY at its given coordinates, extruded `z = 0…height`; CCW preferred (CW input is reversed automatically); concave polygons OK via ear clipping; `prism` is an alias |
| `revolve([[r, z], …], segments)` | Solid of revolution around Z | `segments` optional, default `32`; closed profile in the `(r, z)` half-plane with `r ≥ 0`; keeps the profile's own z values; `r = 0` points collapse onto the axis, allowing closed floors |

```mm
// primitives.mm — one small example of each primitive family
puck  = cylinder(15, 10, 64);                 // z 0..10, r = 15
l_prof = [[0, 0], [30, 0], [30, 5], [5, 5], [5, 25], [0, 25]];
rail  = extrude(l_prof, 8);                   // concave L-profile, z 0..8
ring  = cylinder(12, 6, 48).difference(cylinder(8, 10, 48).translate(0, 0, -2));
sphere_8 = sphere(5, 8);                      // 4 latitude bands -> 48 triangles
cone_24 = cone(5, 10, 24);
torus_24 = torus(10, 3, 24, 12);
wedge_1 = wedge(10, 20, 5);

print(volume(puck), volume(rail), volume(ring));
print(watertight(ring), triangles(sphere_8), volume(cone_24), volume(torus_24), volume(wedge_1));
```

The two `print` lines produce:

```text
7057.234103728344 2000 1503.6617343750006
true 48 258.81904510252065 1677.1474122643306 500
```

- `puck` is a 64-gon prism, so its volume is slightly below `π·15²·10`.
- `rail` has an L-shaped cross-section of area 250 mm² extruded 8 mm → 2,000 mm³.
- `ring` is a 12 mm-radius cylinder 6 mm tall minus an 8 mm-radius through-hole
  (the cutter spans `z = -2…8` after translating down by 2).
- `sphere_8` has 8 meridians and `max(2, 8 / 2) = 4` latitude bands → 48
  triangles. `cone_24` is a 24-gon cone; `torus_24` is a 24 × 12 torus; `wedge_1`
  has volume `10·20·5 / 2 = 500`.

**Segment counts are a quality/speed dial.** A 64-segment cylinder encloses
about 99.84% of a true circle's cross-section; 32 segments give about 99.36%;
16 give about 97.5%. Use 48–96 for large visible curves, 24–32 for screw holes,
and avoid 256+ unless you need it: every extra facet costs CSG time, triangles
and STL bytes. Segment arguments must be integers from `3` to `4096`.

**Polygon lists for `extrude` and `revolve`:** vertices form a simple closed
loop (no self-intersections). Do not repeat the first point at the end and do
not repeat consecutive points. For `extrude`, CCW order viewed from `+Z` is
preferred; clockwise input is reversed automatically. For `revolve`, `r` must
be non-negative; negative radii are rejected and a clockwise profile is
reversed automatically. An `extrude`/`prism` or `revolve` with a degenerate or
self-intersecting polygon is an error.

Example `revolve` profiles: a solid cylinder-like puck is
`revolve([[0, 0], [15, 0], [15, 10], [0, 10]], 48)`. A hollow vase is a closed
loop that goes up the outer wall, across the rim, down the inner wall, across
the inner floor, and back down the axis — see `examples/vase.mm`.

---

## 4. Chaining and transforms

Transforms are methods you chain onto any solid. Each call returns a new mesh.

| Method | Effect |
|---|---|
| `.translate(tx, ty, tz)` | Shift by `(tx, ty, tz)` |
| `.rotate(rx, ry, rz)` | Rotate `rx`, `ry`, `rz` degrees about the fixed world X, then Y, then Z axes |
| `.scale(s)` | Uniform scale about the origin by `s` (must be finite and non-zero) |
| `.scale(sx, sy, sz)` | Per-axis scale about the origin; factors must be finite and non-zero; a negative determinant (an odd number of negative factors) mirrors, and winding is reversed automatically |
| `.mirror("x" \| "y" \| "z")` | Reflect across the plane through the origin perpendicular to that axis |
| `.mirror([nx, ny, nz])` or `.mirror(nx, ny, nz)` | Reflect across the plane through the origin with normal `(nx, ny, nz)`; the normal must be non-zero |

```mm
// transforms.mm — chaining, rotation order, mirrors and scaling
a = box(10, 10, 10);                     // x, y, z = 0..10
b = a.translate(100, 0, 0);              // a is unchanged by chaining
print(bbox(a), volume(b));               // [[0, 0, 0], [10, 10, 10]] 1000
print(bbox(a.rotate(0, 0, 90)));         // [[-10, 0, 0], [0, 10, 10]]
print(volume(a.mirror("x")), volume(a.scale(2)), volume(a.scale(2, 3, 4)));
```

Measured output:

```text
[[0, 0, 0], [10, 10, 10]] 1000
[[-10, 0, 0], [0.0000000000000006123233995736766, 10, 10]]
1000 8000 24000
```

(The rotated `x = -10` face lands on the world origin within `f64` rounding,
hence the `≈ 6e-16` instead of an exact `0`; the geometry is a 10 mm cube.)

Two things beginners trip on:

1. **Grounded primitives already sit on `z = 0`.** A `box(w, d, h)` spans
   `x = 0…w`, `y = 0…d`, `z = 0…h`. To centre it, translate by `(-w/2, -d/2,
   -h/2)`; to stand a centred `sphere` on the plate, translate it up by its
   radius. There is no half-height translate on boxes, cylinders, cones, wedges
   or extrusions.
2. **Order matters.** Transforms compose in call order as seen from the fixed
   world frame. `.translate(10, 0, 0).rotate(0, 0, 90)` moves first and then
   spins around the world origin: a unit cube at the origin ends up around
   `x = -1…0, y = 10…11`. `.rotate(0, 0, 90).translate(10, 0, 0)` spins first
   and then moves, ending around `x = 9…10, y = 0…1`.

Rotation direction examples: a grounded Z-axis cylinder `.rotate(0, 90, 0)`
lies along `+X` (its z range `0…h` maps to `x = 0…h`); `.rotate(90, 0, 0)`
lies along `-Y` (its z range maps to `y = -h…0`). Pass `0` for any axis you
don't use. Note that `.rotate` always rotates around the world origin, not
around an object's centre; translate before or after accordingly.

**Mirroring and negative scale are handled for you.** Reflecting a solid flips
its handedness; millmesh reverses triangle winding automatically so the
mirrored part still has outward normals and positive volume. A zero scale
factor or a zero mirror normal is rejected with a clear error.

---

## 5. CSG booleans

Three operations, each available as a method and as a top-level function:

| Method form | Top-level form | Meaning |
|---|---|---|
| `a.union(b)` or `a.add(b)` | `union(a, b)` or `add(a, b)` | Everything in `a` or `b` |
| `a.sub(b)`, `a.subtract(b)`, or `a.difference(b)` | `difference(a, b)` or `subtract(a, b)` | Everything in `a` that is not in `b` (the cutter is `b`) |
| `a.intersect(b)` or `a.intersection(b)` | `intersection(a, b)` or `intersect(a, b)` | Everything in both `a` and `b` |

There is no top-level `sub(a, b)` function; use the method `a.sub(b)` or
`subtract(a, b)` / `difference(a, b)`.

```mm
// csg.mm — pocket plus a through-hole in a 50 x 40 x 12 mm block
block  = box(50, 40, 12);                              // x 0..50, y 0..40, z 0..12
pocket = box(24, 14, 10).translate(13, 13, 8);         // x 13..37, y 13..27, z 8..18; opens through z = 12
hole   = cylinder(3, 20, 32).translate(44, 8, -4);     // z -4..16; through-hole clear of the pocket
part   = block.difference(pocket).difference(hole);

print(part);
export(part, "csg_block.stl");
```

Measured output for `part`:

```json
{"volume":22318.88392355613,"surface_area":6633.645478578692,"triangles":1000,"vertices":500,"watertight":true,"bounding_box":{"min":[0,0,0],"max":[50,40,12],"size":[50,40,12]}}
```

The pocket is 24 × 14 mm and removes 4 mm of depth from the top face
(`24·14·4 = 1,344` mm³); the 32-gon hole is 6 mm in diameter and removes
≈ 337.1 mm³ through the full 12 mm thickness. `24,000 − 1,344 − 337.1 ≈
22,318.9`.

### Rules that keep booleans clean

millmesh uses BSP-tree booleans with a `1e-6` model-unit plane tolerance,
`2e-6` spatial-hash vertex welding, and T-junction repair. It is reliable when
operands overlap cleanly and degrades predictably when they don't:

1. **Overshoot cutters.** Make every cutting cylinder or box longer than the
   material it passes through — 1–3 mm longer per side. Never let a cutter's
   end cap sit exactly flush with a face of the part. A grounded cylinder spans
   `z = 0…h`; for a through-hole in a plate spanning `z = 0…t`, use
   `cylinder(r, t + 2 * over, seg).translate(x, y, -over)`.
2. **Overlap unions; don't kiss.** Solids you union should interpenetrate by at
   least `0.1–1 mm`, or be clearly separate. Two boxes sharing only a face are
   a coin flip.
3. **Avoid exact tangency.** A hole whose edge is exactly tangent to a wall, or
   a boss exactly flush with a side, invites slivers and large split counts.
   Move it `0.1 mm` or change the radius.
4. **Stay millimetre-scaled.** Features roughly `0.1–1000` mm. Not micrometres,
   not kilometres.
5. **Prefer modest curved cuts.** Every curved cutter adds many planes. For a
   die, 21 cuts with 8-triangle faceted pips take about half a second; 21 cuts
   with 100-triangle round spheres can take minutes and add thousands of faces.

### Check every result

`print(part)` is not decoration. After any boolean, read:

- `watertight` — must be `true` for a printable solid.
- `volume` — positive and in the range you predicted from the primitives.
- `bounding_box` — matches your intended extents.
- `triangles` — if it exploded unexpectedly, your boolean or cutter choice is
  probably too heavy.

If `watertight` is `false`, see
[FAQ question 11](FAQ.md#11-my-boolean-result-has-artifacts-or-watertight-false-what-now)
for the checklist (overshoot, tangency, scale, slivers, T-junctions).

An `intersection` of two solids that don't overlap returns an **empty mesh**
(0 triangles, volume 0, `watertight: false`); that is a valid result, not an
error. Passing an empty mesh or a degenerate/zero-volume mesh into a later
boolean **is** an error (for example `csg: first operand mesh is empty`).
Both operands must be closed solids built from valid, non-degenerate triangles.

---

## 6. `print`, `export`, and `import`

```mm
// io.mm — print and export forms
m = box(10, 20, 30);

export(m, "a.stl");            // binary STL
export(m, "b.ascii.stl");      // ASCII STL (by .ascii.stl suffix)
export(m, "c.obj");            // Wavefront OBJ
export(m, "d.stl", "ascii");   // explicit format argument
export_stl(m, "e.stl");        // binary STL shortcut
export_ascii(m, "f.stl");      // ASCII STL shortcut
export(m, "sub/dir/i.stl");    // nested directories are created automatically

print(volume(m));                                      // 6000
print(m);                                              // metrics JSON
print(watertight(m), triangles(m), vertices(m), area(m)); // true 12 8 2200
```

Measured stdout (the `exported ...` lines from `run` are omitted here):

```text
6000
{"volume":6000,"surface_area":2200,"triangles":12,"vertices":8,"watertight":true,"bounding_box":{"min":[0,0,0],"max":[10,20,30],"size":[10,20,30]}}
true 12 8 2200
```

### `print(...)`

- Takes one or more arguments and prints them joined by single spaces, then a
  newline. Returns `nil`.
- Top-level strings print unquoted; booleans print `true`/`false`; numbers use
  a compact decimal form (`6000`, `2.35`); nested lists print like
  `[[0, 0, 0], [10, 10, 10]]`; a mesh prints as **compact metrics JSON** on one
  line.
- Metrics fields: `volume`, `surface_area`, `triangles`, `vertices`,
  `watertight`, and `bounding_box` with `min`, `max`, `size`.
- In `eval`/REPL, the final value of a program is printed too: a mesh becomes
  pretty-printed metrics JSON, scalars/strings print their value, and `nil`
  prints nothing. `print` lines come first.

### `export(mesh, "path"[, "format"])`

| Call | Output |
|---|---|
| `export(m, "a.stl")` | Binary STL (default for `.stl`) |
| `export(m, "a.ascii.stl")` | ASCII STL (the `.ascii.stl` suffix is checked before `.stl`) |
| `export(m, "a.obj")` | Wavefront OBJ with per-face normals (`f v//vn v//vn v//vn`) |
| `export(m, "a.stl", "ascii")` | Explicit format argument; `"stl"`, `"binary"`, `"bin"`, `"stl-binary"` select binary STL; `"ascii"`, `"stla"`, `"stl-ascii"`, `"ascii-stl"` select ASCII STL; `"obj"`, `"wavefront"` select OBJ |
| `export_stl(m, "a.stl")` | Always binary STL |
| `export_ascii(m, "a.stl")` | Always ASCII STL |

- Exports resolve **relative to the output directory** (`--out <dir>`, default
  the current directory). Parent directories are created automatically:
  `export(m, "sub/dir/i.stl")` succeeds even if `sub/dir` does not exist.
- Absolute paths, drive prefixes, `:` characters and `..` traversal are
  rejected (`path must stay inside the working directory` / `absolute paths
  are not allowed`). Export to a relative path under the output directory.
- Formats are inferred from `.stl`, `.ascii.stl`, or `.obj`; any other
  extension without an explicit format argument is an error (`cannot infer
  format`). Unknown explicit formats are errors too.
- Exports happen in statement order, and a failed `print`/statement prevents
  later exports and makes `run` exit 1 with no partial stdout claimed as
  success. Put verification `print` calls before `export` for clarity.
- Binary STL uses `f32` coordinates, 80-byte header, `u32` triangle count and
  50 bytes per triangle (`84 + 50 × triangles` bytes). ASCII STL prints `solid
  millmesh` and scientific-notation vertices. OBJ prints `v` and per-face `vn`
  records plus `f a//n b//n c//n` faces.
- STL is unitless on disk; millmesh never rescales, so modelling in
  millimetres yields millimetre coordinates in the slicer. The binary header
  literally reads `millmesh binary STL - units: model units (mm by convention)`.

### `import("path.stl")` and `import_stl("path.stl")`

- Reads **binary or ASCII STL** (auto-detected), welds vertices, recomputes
  normals from geometry, and returns a mesh value.
- Imports resolve **relative to the scene file's directory**, not the process
  working directory.
- The same sandbox applies as for exports: relative paths only, no absolute
  paths, drive prefixes, `:` or `..`; an import cannot escape the scene
  directory.
- `import` supports STL only in v0.1. To measure an STL directly from the shell
  use `millmesh info model.stl`; inside the DSL use `volume`, `area`,
  `triangles`, `watertight`, and `bbox`.

---

## 7. Putting it together: a drilled plate

```mm
// plate.mm — 50 x 30 x 6 mm plate with a 16 mm centre bore and four M4 clearance holes
w = 50;
d = 30;
t = 6;
bore_r = 8;
hole_r = 2.25;       // 4.5 mm clearance for M4
inset = 7;
seg_big = 48;
seg_small = 24;
over = 4;            // cutter overshoot per side

// Plate is grounded at the origin: x 0..50, y 0..30, z 0..6.
plate = box(w, d, t);

// Bore at the plate centre: grounded cylinder z 0..(t + 2*over), shifted down by over.
bore = cylinder(bore_r, t + 2 * over, seg_big).translate(w / 2, d / 2, -over);

hx = w / 2 - inset;  // 18: hole centre offset from plate centre
hy = d / 2 - inset;  // 8
h1 = cylinder(hole_r, t + 2 * over, seg_small).translate(w / 2 - hx, d / 2 - hy, -over);
h2 = cylinder(hole_r, t + 2 * over, seg_small).translate(w / 2 + hx, d / 2 - hy, -over);
h3 = cylinder(hole_r, t + 2 * over, seg_small).translate(w / 2 - hx, d / 2 + hy, -over);
h4 = cylinder(hole_r, t + 2 * over, seg_small).translate(w / 2 + hx, d / 2 + hy, -over);

part = plate.difference(bore).difference(h1).difference(h2).difference(h3).difference(h4);

print(part);
export(part, "plate.stl");
```

Measured results for `plate.mm`:

| Metric | Measured | Derivation |
|---|---|---|
| `volume` | `7419.7124` mm³ (≈ 7,420) | plate `50·30·6 = 9,000` minus 48-gon bore (`≈ 1,202.9`) and four 24-gon holes (`≈ 377.4`) |
| `surface_area` | `4072.9390` mm² (≈ 4,073) | top/bottom faces, four outer sides, bore wall, four hole walls |
| `watertight` | `true` | five cutters, all overshooting `z = -4…10` through the 6 mm plate |
| `bounding_box` | min `[0, 0, 0]`, max `[50, 30, 6]` | grounded plate on the build plate |
| `triangles` / `vertices` | 9,830 / 4,907 | five cuts in a 48/24-gon layout; this is a heavy BSP case but still runs in about 0.1 s in release |
| `plate.stl` | 491,584 bytes | binary STL (`84 + 50 × 9,830`) |

Hole centres are at `(7, 7)`, `(43, 7)`, `(7, 23)`, and `(43, 23)`; the bore
centre is `(25, 15)`. If you need a lighter mesh, lower `seg_big`/`seg_small`
(for example 32/16) or split the plate into simpler operations.

---

## 8. Common errors and how to read them

Errors print as `line L, col C: message` and the CLI exits with status 1.
Typical messages and fixes:

| What you see | Likely cause | Fix |
|---|---|---|
| `expected ';' after statement, found ...` | Missing semicolon between statements (newlines do not separate statements) | End each statement with `;` |
| `undefined variable 'x'` | Typo, or used before assignment | Define it above first use; names are case-sensitive |
| `box() expects 3 argument(s), got 2` | Wrong argument count | Compare with the tables above and the README |
| `box(): width must be a positive finite number, got 0` | Zero or negative dimension/radius | Use a positive value; for scaling use `.scale` |
| `cylinder(): argument 3 must be an integer between 3 and 4096, got 2` | Missing/out-of-range/non-integer segment count | Pass an integer such as `32`, 3–4096 |
| `scale factors must be non-zero` | A zero scale factor | Use `.mirror` for reflection or a non-zero factor |
| `mirror normal must be non-zero` | `.mirror(0, 0, 0)` | Give a real normal, e.g. `.mirror(1, 0, 0)` |
| `unknown function 'foo'` / `unknown mesh method 'foo'` | Misspelled builtin or method | Check exact names; top-level `sub(a,b)` does not exist, use `a.sub(b)` or `subtract(a,b)` |
| `operator '>' must be a number, got ...` or `unexpected character '>'` | Comparisons are not in v0.1 | Compute and print numeric values; branch in the host program, not the DSL |
| `csg: ... mesh is empty` / `degenerate triangle` / `non-finite` | Boolean operand is empty or invalid | Check earlier steps with `print(stage)`; disjoint intersection yields an empty mesh and cannot be booleaned further |
| `watertight: false` | Geometry problem in CSG (rare after repair; e.g. tangency/slivers) | Overshoot cutters, remove tangencies, lower segments, keep millimetre scale |
| `division by zero` / `modulo by zero` | Literal zero or variable evaluated to zero | Guard the formula in your parameter block |
| `export(): cannot infer format from path` / `unknown format` | Unsupported extension or format string | Use `.stl`, `.ascii.stl`, `.obj`, or pass `"stl"`, `"binary"`, `"ascii"`, `"obj"` |
| `path must stay inside the working directory` / `absolute paths are not allowed` | Absolute or `..` path in `export`/`import` | Use a relative path inside `--out` or the scene directory |
| `export(): cannot write ...` | Permission/disk error or target is a directory | Use a writable relative file path. Missing parent directories are created automatically |

**Debugging strategy:** bisect the scene. `print` after each stage, confirm
volume and watertightness at every step, then add the next boolean. A failure
that appears at step 4 is almost always caused by step 4's operands, not by
step 1.

Common syntax mistakes: using `=` inside an expression (`x = y = 1` is not
supported), missing commas in argument lists, calling a method without
parentheses (`.translate 1, 2, 3`), or using `sub(a, b)` as a top-level call.
Strings must use double quotes; newlines inside a string literal are not
allowed (use `\n`). A UTF-8 BOM at the start of the file is fine.

---

## 9. Style guide for agent-written `.mm` files

- **Header comment:** file name, one-line purpose, units assumption (`mm`).
- **Parameter block first:** every free dimension as a named variable at the
  top, with short trailing comments for non-obvious ones (`// M4 clearance`).
- **Derived dimensions next:** `hx = w / 2 - inset`,
  `cut_h = t + 2 * eps`, `cut_z = -eps`.
- **Semicolons on every statement.** One statement per line reads well, but
  the semicolon is what separates statements.
- **Build sub-solids, then combine:** name them (`plate`, `bore`, `part`)
  instead of writing one giant chained expression. Named stages are printable
  and reviewable.
- **Ground parts on `z = 0`:** boxes, cylinders, cones, wedges and extrusions
  already start there; translate `sphere`/`torus` (centred on the origin) or
  `revolve` profiles as needed.
- **Cutters last, with overshoot:** never reuse the part's exact height for a
  through-cutter; extend it past both faces and start it below the bottom.
- **`print(part)` before `export(part, "part.stl")`:** verify, then write the
  file.
- **Keep it small:** one part per file. For assemblies, use one `.mm` per
  printable part plus a comment describing how they fit. For a 5 × 5 hole grid,
  generate the `.mm` text from your own program or write the 25 chained
  `.difference(...)` calls; v0.1 has no loops.
- **Prefer `import("...")` only when needed:** imports are STL-only, resolve
  next to the scene, and cannot use `..` or absolute paths.

---

## 10. Using scenes from the CLI, MCP, and Rust

### CLI

| Command | What it does |
|---|---|
| `millmesh run scene.mm --out out` | Runs the scene, prints its `print(...)` lines, then one `exported <path> (<format>, <bytes> bytes)` line per exported file. Creates `out` and nested export folders. Exit 1 with no partial stdout on failure. |
| `millmesh eval "volume(box(10, 20, 30))"` | Evaluates DSL code; prints `print(...)` lines then the final value (scalars as text, meshes as pretty metrics JSON, `nil` as nothing). `--out dir` sets the export directory; default is the current directory. Multi-statement programs work (`x = box(1,1,1); volume(x)`). |
| `millmesh info model.stl` | Imports binary or ASCII STL and prints pretty JSON: `file`, `format`, `bytes`, `volume`, `surface_area`, `triangles`, `vertices`, `watertight`, `bounding_box.{min,max,size}`. |
| `millmesh repl [--out dir]` | Interactive shell. Variables persist; multi-line input continues while parentheses/brackets are open. Commands: `:help`, `:vars`, `:out [dir]`, `:reset`, `:quit` (`:q`/`:exit` also quit). When stdin is piped, prompts are suppressed. |
| `millmesh mcp` | Starts the stdio MCP server. It writes nothing at startup; stdout is protocol-only. |
| `millmesh --help` / `--version` | Usage text / `millmesh 0.1.0`. |

`millmesh run` examples: `millmesh run examples/bracket.mm --out out`,
`millmesh run examples/dice.mm --out out`. Flags must come as `--out dir` or
`--out=dir`; `-h`/`--help` after a subcommand prints usage.

### MCP

`millmesh mcp` speaks JSON-RPC 2.0 over stdio: newline-delimited JSON by
default, with `Content-Length` framed messages also accepted (responses use the
request's framing). Protocol versions `2025-06-18`, `2025-03-26`, and
`2024-11-05` are supported. The tools are:

| Tool | Arguments | Result |
|---|---|---|
| `model_dsl` | `source` (DSL program) | Runs in an isolated temp directory (deleted afterwards); returns `prints`, `files` (`name`, `format`, `bytes`, `metrics`), top-level `metrics`, and `value`. |
| `export_stl` | `source`, optional `format` (`binary` default or `ascii`), optional `save_path` | Returns `format`, `bytes`, `encoding` (`base64` for binary, `utf8` for ASCII), `data`, `metrics`, optional `saved_to`, optional `prints`. The mesh is the last mesh-valued expression. |
| `mesh_info` | **Exactly one of** `source`, `stl_base64`, or `path` | Returns `format` (`dsl`, `stl-binary`, `stl-ascii`) and `metrics`; `bytes` and (for `path`) `path` are included when applicable. Passing zero or multiple sources is a tool error (`isError: true`). |
| `csg` | `operation` (`union`, `difference`, `intersection`), `a`, `b` (DSL expressions producing meshes) | Returns `operation` and `metrics` of the result. |

A tool call is `{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"mesh_info","arguments":{"source":"box(10, 20, 30)"}}}`.
Successful calls return `content` (one text block of pretty JSON),
`structuredContent` (the same value), and `isError: false`; tool failures
return `isError: true` with an `Error: ...` text block. Notifications produce
no response. `mesh_info` with `source` uses the DSL export sandbox; with
`path` it reads an STL file on the server machine; with `stl_base64` it decodes
binary or ASCII STL bytes.

### Rust library

The `.mm` parser and geometry kernel are part of the `millmesh` crate:

- `millmesh::primitives::{make_box, make_sphere, make_cylinder, make_cone,
  make_torus, make_wedge, make_extrude, make_prism, make_revolve}`
- `millmesh::csg::{union, difference, intersection}`
- `millmesh::mesh::Mesh` with `translated`, `rotated`, `scaled`, `mirrored`,
  `face_normals`, `vertex_normals`, `volume`, `surface_area`, `bounds`,
  `is_watertight`, `metrics`
- `millmesh::io::{export_stl_binary, export_stl_ascii, export_obj, import_stl,
  import_stl_with_format}`
- `millmesh::dsl::{parse_program, Runner, Value}` and `millmesh::mcp::serve`

The DSL is a thin, readable front end over these APIs.

---

## 11. Pocket reference

```text
// --- values and operators
a = 10; b = a * 2 + 0.5; s = "text"; flag = true; pts = [[0, 0], [10, 0]];
// + - * / %  unary + -  parentheses; semicolons separate statements

// --- primitives (Z up, millimetres)
box(w, d, h);                              // grounded: 0..w, 0..d, 0..h
sphere(r);  sphere(r, segments);           // centred on origin; default 24
cylinder(r, h);  cylinder(r, h, segments); // z 0..h, centred in XY; default 24
cone(r, h);  cone(r, h, segments);         // base z 0, apex z h; default 24
torus(R, r);  torus(R, r, segMajor, segMinor); // centred on origin; defaults 32, 16
wedge(w, d, h);                            // grounded; tall at y=0, zero at y=d
extrude([[x, y], ...], height);            // z 0..height; alias: prism
revolve([[r, z], ...]);  revolve(profile, segments); // keeps profile z; default 32

// --- transforms (chainable; rotation in degrees, fixed X then Y then Z)
m.translate(tx, ty, tz);
m.rotate(rx, ry, rz);
m.scale(s);  m.scale(sx, sy, sz);          // non-zero factors; negative may mirror
m.mirror("x");  m.mirror("y");  m.mirror("z");
m.mirror([nx, ny, nz]);  m.mirror(nx, ny, nz);

// --- CSG
a.union(b);  a.add(b);        union(a, b);  add(a, b);
a.sub(b);  a.subtract(b);  a.difference(b);  difference(a, b);  subtract(a, b);
a.intersect(b);  a.intersection(b);  intersection(a, b);  intersect(a, b);

// --- queries
volume(m);  surface_area(m);  area(m);  triangles(m);  vertices(m);
watertight(m);  is_watertight(m);  bbox(m);

// --- I/O
print(a, b, ...);
export(m, "part.stl");  export(m, "part.ascii.stl");  export(m, "part.obj");
export(m, "part.stl", "ascii");  export_stl(m, "part.stl");  export_ascii(m, "part.stl");
import("part.stl");  import_stl("part.stl");
```

**Remember:** semicolons, grounded boxes/cylinders/cones/wedges/extrusions,
centred spheres/tori, millimetres, Z up, overshoot cutters, `print` before
`export`, and no absolute or `..` paths. The README and source code are the
final authority if anything here drifts.

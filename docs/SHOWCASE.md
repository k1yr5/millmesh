# Showcase — Five Parts an Agent Builds with millmesh

Five concrete, printable parts, each with a complete `.mm` scene and the
metrics the shipped kernel produces for it. They progress from a two-boolean
bracket to a multi-cutout enclosure and cover `box`, `cylinder`, `sphere`,
`wedge`, `extrude`, transforms and CSG. (See [DSL_GUIDE.md](DSL_GUIDE.md) for
the language tutorial and `examples/` for four more scenes.)

> **How to read this page**
>
> - **Every code block is a complete, runnable `.mm` program.** Statements are
>   separated by semicolons. Save a block as `bracket.mm` (or `stand.mm`,
>   `dice.mm`, `vase.mm`, `enclosure.mm`) and run it with:
>
>   ```bash
>   millmesh run bracket.mm --out out
>   ```
>
>   Run from the directory containing the scene, or pass its path. Exports go
>   to `--out out` (default: the current directory). On Windows the binary is
>   `millmesh.exe`.
> - **Placement convention:** Z is up, units are millimetres. `box`,
>   `cylinder`, `cone`, `wedge` and `extrude` grow from the origin into +X, +Y
>   and +Z, so every part here is already grounded on `z = 0`. `sphere` and
>   `torus` are centred on the origin; `revolve` keeps the z values of its
>   profile.
> - **Numbers are measured, not estimated.** Each section's metrics table comes
>   from running the exact code block above it with the release binary on
>   Windows 11 x86_64 (`millmesh 0.1.0`, Rust 1.100.1). Volumes and areas are
>   in mm³ and mm²; the binary STL is `f32`, so `millmesh info out/bracket.stl`
>   can differ from the printed `f64` volume in the fourth decimal.
> - **Triangle counts are real.** BSP splitting adds faces around cuts; the
>   triangle counts below are what the current kernel prints, not a promise
>   that a future version will split identically. Volume, surface area,
>   bounding box and watertightness are the stable checks.
> - **Verify before printing:** every scene here prints `"watertight": true`
>   and its exported binary STL re-imports as watertight with `millmesh info`.
>   If yours doesn't, see
>   [FAQ question 11](FAQ.md#11-my-boolean-result-has-artifacts-or-watertight-false-what-now).

| # | Part | Primitives used | CSG calls | Measured volume | Bounding box (mm) | Triangles |
|---|---|---|---:|---:|---|---:|
| 1 | [Mounting bracket](#1-mounting-bracket) | `box`, `cylinder` | 1 union + 4 differences | 24,612 mm³ | 60 × 34 × 44 | 7,134 |
| 2 | [Phone stand](#2-phone-stand) | `wedge`, `box` | 1 union + 1 difference | 223,811 mm³ | 72 × 84 × 74 | 212 |
| 3 | [Parametric dice](#3-parametric-dice) | `box`, `sphere` | 21 differences | 7,830 mm³ | 20 × 20 × 20 | 4,824 |
| 4 | [Faceted vase](#4-faceted-vase) | `extrude` ×2 | 1 difference | 103,601 mm³ | 68 × 68 × 90 | 500 |
| 5 | [Enclosure with cutouts](#5-enclosure-with-cutouts) | `box`, `cylinder` | 1 + 6 differences | 35,824 mm³ | 90 × 64 × 30 | 1,928 |

---

## 1. Mounting bracket

**Prompt to an agent:** *"Design an L-bracket I can print: 60 mm wide, 6 mm
thick, 44 mm tall upright, 34 mm deep base, with two M4 clearance holes in the
base and two in the upright. Give me the STL and confirm it's watertight."*

**What it teaches:** grounding a plate on `z = 0` without half-height
translations, rotating a grounded cylinder onto the −Y axis for the upright
holes, overshooting cutters past both faces, and keeping union operands from
sharing flush side faces.

```mm
// bracket.mm — 60 mm wide L-bracket; two M4 holes in the base, two in the upright
w         = 60;          // base width (X)
d         = 34;          // base depth (Y)
t         = 6;           // base thickness (Z)
up_w      = 56;          // upright width, inset 2 mm each side
up_d      = 6;           // upright thickness (Y)
up_h      = 44;          // upright height (Z)
up_y      = 8;           // upright starts at y = 8, ends at y = 14 (inside base)
hole_r    = 2.3;         // 4.6 mm clearance hole for M4
hole_seg  = 32;
eps       = 3;           // cutter overshoot per side

// Base plate sits on the build plate: x 0..60, y 0..34, z 0..6.
base = box(w, d, t);

// Upright: x 2..58, y 8..14, z 0..44; overlaps the base by 6 mm in Z.
upright = box(up_w, up_d, up_h).translate(2, up_y, 0);
body = base.union(upright);

// Two vertical M4 holes through the base (x 14 and 46, y 25).
base_hole_1 = cylinder(hole_r, t + 2 * eps, hole_seg).translate(14, 25, -eps);
base_hole_2 = cylinder(hole_r, t + 2 * eps, hole_seg).translate(46, 25, -eps);

// Two horizontal M4 holes through the upright at z = 28. A grounded cylinder
// rotated +90 deg about X points along -Y; translate Y to 14 + eps so it spans
// y = 5..17 and overshoots both faces of the 8..14 upright.
upright_hole_1 = cylinder(hole_r, up_d + 2 * eps, hole_seg).rotate(90, 0, 0).translate(16, 14 + eps, 28);
upright_hole_2 = cylinder(hole_r, up_d + 2 * eps, hole_seg).rotate(90, 0, 0).translate(44, 14 + eps, 28);

part = body
    .difference(base_hole_1)
    .difference(base_hole_2)
    .difference(upright_hole_1)
    .difference(upright_hole_2);

print(part);
export(part, "bracket.stl");
```

### Measured results

| Metric | Measured | Notes |
|---|---|---|
| `volume` | **≈ 24,612 mm³** (`24611.7013`) | base `60·34·6 = 12,240` + upright `56·6·44 = 14,784` − overlap `56·6·6 = 2,016` = `25,008`; four 32-gon holes of `r = 2.3`, depth `6` remove `4 × 99.07 = 396.3` |
| `surface_area` | ≈ 10,134 mm² (`10134.1754`) | outer faces plus four hole walls (`2πrh`-like polygon walls) |
| `triangles` / `vertices` | 7,134 / 3,561 | many are BSP split faces around the four cuts |
| `bounding_box.size` | `[60, 34, 44]` mm | X 0…60, Y 0…34, Z 0…44 |
| `watertight` | `true` | closed boxes with clean overlap, cutters overshoot into air |
| Export | `bracket.stl`, 356,784 bytes | binary STL, 7,134 triangles; re-imports watertight via `millmesh info` |

**Why four holes don't mean four hazards:** every cutter extends past the
material on both sides (`eps = 3`), so no cutter end cap is flush with a
bracket face. The upright is inset 2 mm in X and starts at `y = 8` inside the
base, and the upright holes avoid the upright's side faces. The base holes sit
at `y = 25`, clear of the upright at `y = 8…14`.

**Next tweak:** change `up_h` to `58` (and `up_y`/hole Z if needed), widen
`hole_r` to `2.9` for M5 clearance, or change `w`/`d`. Print with the base flat
on the bed.

---

## 2. Phone stand

**Prompt to an agent:** *"Make a printable phone stand about 72 mm wide that
holds the phone at roughly 40–50° from vertical, with a lip so it doesn't slide
off and a cable notch in the lip. 3D print it."*

**What it teaches:** using the grounded `wedge` primitive for a sloped dock,
unioning an inset lip without flush side faces, and cutting a cable notch that
actually removes material with a box that overshoots the lip on all sides.

```mm
// stand.mm — 72 mm wide wedge phone stand with a front lip and cable notch
width   = 72;       // X
depth   = 84;       // Y, back (y = 0) to front (y = 84)
back_h  = 74;       // height of the tall back edge
lip_h   = 14;       // front lip height
lip_d   = 6;        // lip depth along Y
lip_y   = 70;       // lip starts at y = 70 and ends at y = 76
notch_w = 20;       // cable notch width (X)
notch_z = 6;        // sill height left under the cable

// Wedge: tall at the back (y = 0, z = 74) and tapering to z = 0 at y = 84.
base = wedge(width, depth, back_h);

// Front lip, inset 4 mm from each side so the union has no flush side faces.
lip = box(width - 8, lip_d, lip_h).translate(4, lip_y, 0);

// Cable notch: removes the top-centre of the lip, leaving a 6 mm sill.
notch_w_box = box(notch_w, lip_d + 8, 20).translate((width - notch_w) / 2, lip_y - 4, notch_z);

part = base.union(lip).difference(notch_w_box);

print(part);
export(part, "stand.stl");
```

### Measured results

| Metric | Measured | Notes |
|---|---|---|
| `volume` | **≈ 223,811 mm³** (`223810.7799`) | wedge `0.5·72·84·74 = 223,776` + lip `64·6·14 = 5,376` − lip/wedge overlap − cable notch; the notch cuts through the lip and the front of the sloped ramp, leaving a 6 mm sill |
| `surface_area` | ≈ 26,280 mm² (`26279.9615`) | measured net surface after union and notch |
| `triangles` / `vertices` | 212 / 108 | wedge (8 triangles) + lip box; the union and notch split a modest number of faces |
| `bounding_box.size` | `[72, 84, 74]` mm | X 0…72, Y 0…84, Z 0…74 |
| `watertight` | `true` | closed wedge and box, notch box overshoots lip front/back/top |
| Export | `stand.stl`, 10,684 bytes | binary STL, 212 triangles; re-imports watertight |

**Geometry check:** the ramp rises from `z = 0` at `y = 84` to `z = 74` at
`y = 0`; the slope angle is `atan(74 / 84) ≈ 41.4°` from horizontal, so a phone
resting on it reclines at about 48.6° from vertical. The lip at `y = 70…76`
reaches `z = 14` (about 2 mm above the ramp surface there), and the cable
channel is 20 mm wide with a 6 mm sill. The lip is inset 4 mm from each side of
the 72 mm body.

**Next tweak:** widen `notch_w` to `24`, raise or lower `back_h` to change the
recline angle, adjust `lip_h`/`lip_y` for thicker phones, or raise `width` to
`84` for a tablet stand. `examples/phone_stand.mm` is an alternative design
using a separate backrest and a round cable hole.

---

## 3. Parametric dice

**Prompt to an agent:** *"Model a 20 mm six-sided die with recessed pips in the
standard 1–6 layout. I want the size and pip size as parameters so I can make a
16 mm version too."*

**What it teaches:** variables as a real parametric interface, grounded cube
faces at `0` and `size`, and faceted pip cutters. Each pip is
`sphere(pip_r, 4)` — a 4-segment sphere, which is a square bipyramid with 8
triangles. That is deliberate: 21 sequential cuts with 8-triangle cutters
finish in about half a second in release, while rounder spheres fragment the BSP
mesh heavily (see [FAQ question 10](FAQ.md#10-what-are-the-performance-limits)).

```mm
// dice.mm — parametric 20 mm D6 with faceted pip dimples (opposite faces sum to 7)
size     = 20;      // cube edge (mm)
pip_r    = 2.3;     // pip cutter radius
pip_off  = 3.8;     // pip offset from face centre
row_off  = 4.5;     // extra row offset for the 6-pip face
diag_off = 3.5;     // diagonal offset for the 2-pip face
pip_seg  = 4;       // 4-segment sphere = 8-triangle square bipyramid

c = size / 2;       // 10
o = pip_off;        // 3.8
q = row_off;        // 4.5
r = diag_off;       // 3.5
s = pip_r;          // 2.3
n = pip_seg;        // 4

pip = sphere(s, n);
part = box(size, size, size);

// Top face z = size: 1 pip
part = part.difference(pip.translate(c, c, size));
// Bottom face z = 0: 6 pips
part = part.difference(pip.translate(c - o, c - q, 0));
part = part.difference(pip.translate(c + o, c - q, 0));
part = part.difference(pip.translate(c - o, c, 0));
part = part.difference(pip.translate(c + o, c, 0));
part = part.difference(pip.translate(c - o, c + q, 0));
part = part.difference(pip.translate(c + o, c + q, 0));
// Front face y = 0: 2 pips
part = part.difference(pip.translate(c - r, 0, c + r));
part = part.difference(pip.translate(c + r, 0, c - r));
// Back face y = size: 5 pips
part = part.difference(pip.translate(c - o, size, c - o));
part = part.difference(pip.translate(c - o, size, c + o));
part = part.difference(pip.translate(c + o, size, c - o));
part = part.difference(pip.translate(c + o, size, c + o));
part = part.difference(pip.translate(c, size, c));
// Left face x = 0: 3 pips
part = part.difference(pip.translate(0, c - o, c - o));
part = part.difference(pip.translate(0, c, c));
part = part.difference(pip.translate(0, c + o, c + o));
// Right face x = size: 4 pips
part = part.difference(pip.translate(size, c - o, c - o));
part = part.difference(pip.translate(size, c + o, c - o));
part = part.difference(pip.translate(size, c - o, c + o));
part = part.difference(pip.translate(size, c + o, c + o));

print(part);
export(part, "dice.stl");
```

### Measured results

| Metric | Measured | Notes |
|---|---|---|
| `volume` | **≈ 7,830 mm³** (`7829.6623`) | cube `8,000` − 21 half-bipyramids. A full `sphere(2.3, 4)` is a square bipyramid of volume `≈ 16.22` mm³; half of it lies inside the cube, so each pip removes `≈ 8.11` mm³ (`21 × 8.11 = 170.34`) |
| `surface_area` | ≈ 2,563 mm² (`2562.6324`) | cube `2,400` minus 21 flat pip openings plus the 21 faceted dimple walls |
| `triangles` / `vertices` | 4,824 / 2,414 | 21 cuts, each adding a faceted dimple |
| `bounding_box.size` | `[20, 20, 20]` mm | X, Y, Z each 0…20 |
| `watertight` | `true` | pips are well separated on each face; opposite faces sum to 7 |
| Export | `dice.stl`, 241,284 bytes | binary STL, 4,824 triangles; re-imports watertight (about 0.5 s in release) |

**Parametric check:** to make a 16 mm die, set `size = 16`, `pip_off = 3.0`,
`row_off = 3.6`, `diag_off = 2.8`, and `pip_r = 2.0`; the expressions for `c`,
`o`, `q`, and `r` propagate the new positions to all 21 pips. Keep
`pip_off + row_off + pip_r` comfortably below `size / 2` so pips never break
through an edge.

**Printing note:** the dimples are crisp square pyramids (opening about
4.6 mm across, 2.3 mm deep), which reads well on FDM at 0.12–0.2 mm layers. For
rounder pips, increase `pip_seg` (for example `6` or `8`) and expect slower
builds and more triangles; `examples/dice.mm` is a fixed-parameter version of
this scene.

---

## 4. Faceted vase

**Prompt to an agent:** *"Design a faceted vase or pen pot about 90 mm tall
with an eight-lobed fluted profile, 3 mm floor and walls thick enough to print
in vase mode or with two perimeters. Use extrusion."*

**What it teaches:** a non-trivial concave polygon in `extrude` (ear clipping
handles the eight lobes), scaling a copy in XY for the cavity, and using
grounded extrusions with a cavity that overshoots the open top.

```mm
// vase.mm — 8-lobed faceted vase from a star profile extruded along Z
profile = [
  [34, 0], [26.793, 11.098], [24.042, 24.042], [11.098, 26.793],
  [0, 34], [-11.098, 26.793], [-24.042, 24.042], [-26.793, 11.098],
  [-34, 0], [-26.793, -11.098], [-24.042, -24.042], [-11.098, -26.793],
  [0, -34], [11.098, -26.793], [24.042, -24.042], [26.793, -11.098]
];
height     = 90;
cav_h      = 100;    // overshoots the top: cavity spans z = floor..103
floor      = 3;
wall_scale = 0.8;    // cavity radii are 80% of the outer profile

// Grounded extrude: z = 0..90. Profile is centred in XY by its own coordinates.
outer = extrude(profile, height);

// Cavity: z = 0..100, scaled in XY, then lifted to z = 3..103.
cavity = extrude(profile, cav_h).scale(wall_scale, wall_scale, 1).translate(0, 0, floor);

part = outer.difference(cavity);

print(part);
export(part, "vase.stl");
```

### Measured results

| Metric | Measured | Notes |
|---|---|---|
| `volume` | **≈ 103,601 mm³** (`103601.2610`) | outer star area `≈ 3,018.6` mm² × `90` − cavity area (`0.8² × 3,018.6 ≈ 1,931.9`) × `87` (from z = 3 to 90); the rounded profile coordinates account for the small difference from the analytic estimate |
| `surface_area` | ≈ 39,829 mm² (`39829.0142`) | outer sides, rim, bottom, cavity floor, and cavity walls |
| `triangles` / `vertices` | 500 / 252 | 16-gon profile extruded (224 side/cap triangles) with the cavity cut adding splits |
| `bounding_box.size` | `[68, 68, 90]` mm | X and Y −34…34, Z 0…90 (grounded floor at z = 0) |
| `watertight` | `true` | both solids are extruded simple polygons; cavity overshoots the top by 13 mm |
| Export | `vase.stl`, 25,084 bytes | binary STL, 500 triangles; re-imports watertight |

**Wall thickness:** `6.8 mm` at the lobes (`34 − 0.8 × 34`), `5.8 mm` at the
valleys (`29 − 0.8 × 29`), and a `3 mm` floor. The eight lobes are 45° apart,
so the 16-edge outline reads as a crisp fluted vase rather than a smooth
cylinder. Open top, closed floor, grounded at `z = 0`.

**Variations:** `wall_scale = 0.86` thins the walls to `≈ 4.8 / 4.1 mm`;
`height = 120` with `cav_h = 130` makes a taller vase; changing `floor` moves
the cavity automatically. For a round turned vase, see `examples/vase.mm`,
which uses `revolve(profile, 64)`.

---

## 5. Enclosure with cutouts

**Prompt to an agent:** *"Make an open-top project enclosure, 90 × 64 × 30 mm
outer, 2.5 mm walls, 3 mm floor. Add a 12 × 7 mm USB-C port on the front wall
centered 12 mm up, a 12 mm round button hole on the right wall at mid-height,
and four 3 × 30 mm vent slots in the floor. Export STL."*

**What it teaches:** a hollow shell via box-minus-box in grounded coordinates,
port cutouts on different faces (including rotating a grounded cylinder onto
the X axis), multiple vent slots in the floor, and overshooting every cutter.

```mm
// enclosure.mm — 90 x 64 x 30 mm vented open-top enclosure, 2.5 mm walls, 3 mm floor
ow      = 90;
od      = 64;
oh      = 30;
wall    = 2.5;
floor   = 3;
eps     = 2;

port_w  = 12;
port_h  = 7;
port_z  = 12;      // port centre height

btn_r   = 6;
btn_z   = 15;
btn_seg = 32;

slot_w  = 3;
slot_l  = 30;

// Outer block grounded on the build plate: x 0..90, y 0..64, z 0..30.
outer = box(ow, od, oh);

// Cavity: 85 x 59 mm, starts at z = 3 and overshoots the open top by 5 mm.
cav_h  = oh - floor + 5;
cavity = box(ow - 2 * wall, od - 2 * wall, cav_h).translate(wall, wall, floor);
shell  = outer.difference(cavity);

// USB-C port through the front wall (y = 64): cutter spans y = 59.5..66.
port = box(port_w, wall + 2 * eps, port_h).translate((ow - port_w) / 2, od - wall - eps, port_z - port_h / 2);

// 12 mm button hole through the right wall (x = 90): lay a Z cylinder along +X.
button = cylinder(btn_r, wall + 2 * eps, btn_seg).rotate(0, 90, 0).translate(ow - wall - eps, od / 2, btn_z);

// Four 3 x 30 mm vent slots through the 3 mm floor, centred on x = 30, 40, 50, 60.
slot1 = box(slot_w, slot_l, floor + 2 * eps).translate(30 - slot_w / 2, (od - slot_l) / 2, -eps);
slot2 = box(slot_w, slot_l, floor + 2 * eps).translate(40 - slot_w / 2, (od - slot_l) / 2, -eps);
slot3 = box(slot_w, slot_l, floor + 2 * eps).translate(50 - slot_w / 2, (od - slot_l) / 2, -eps);
slot4 = box(slot_w, slot_l, floor + 2 * eps).translate(60 - slot_w / 2, (od - slot_l) / 2, -eps);

part = shell
    .difference(port)
    .difference(button)
    .difference(slot1)
    .difference(slot2)
    .difference(slot3)
    .difference(slot4);

print(part);
export(part, "enclosure.stl");
```

### Measured results

| Metric | Measured | Notes |
|---|---|---|
| `volume` | **≈ 35,824 mm³** (`35824.0699`) | outer `172,800` − cavity `85·59·27 = 135,405` = `37,395`; minus USB port `210`, 32-gon button hole `280.9`, four floor slots `1,080` |
| `surface_area` | ≈ 28,404 mm² (`28404.3524`) | open-top shell with port, button hole and slot walls (an earlier analytic sketch of `29,149` over-counted; this is the measured kernel value) |
| `triangles` / `vertices` | 1,928 / 954 | box cuts plus the 32-gon button cylinder |
| `bounding_box.size` | `[90, 64, 30]` mm | X 0…90, Y 0…64, Z 0…30 |
| `watertight` | `true` | every cutter spans the wall it crosses and overshoots into air or the cavity |
| Export | `enclosure.stl`, 96,484 bytes | binary STL, 1,928 triangles; **open-top shell** (lid not included); re-imports watertight |

**Reading the cavity math:** the cavity cutter is 85 × 59 × 32 mm, translated
to `(2.5, 2.5, 3)`, so it spans `x = 2.5…87.5`, `y = 2.5…61.5`, `z = 3…35`.
The part above `z = 30` is outside the outer box, which is why only 27 mm of
cutter height removes material. The 5 mm overshoot guarantees no cutter face is
coplanar with the open top.

**Mating parts:** the open top takes a simple 90 × 64 × 3 mm lid
(`box(90, 64, 3)` exported separately) or a lid with a 2.4 mm lip sized for the
85 × 59 mm opening, allowing roughly 0.1–0.3 mm clearance per side depending on
your printer. Keep the lid in its own `.mm` file, as one STL per printed part.

**Next tweak:** change `port_z` to `15`, swap `port_w`/`port_h` for a micro-USB
opening, or copy a `slot` line with a new X offset. A 12 mm button hole fits a
standard 12 mm panel-mount button; adjust `btn_r` for your part.

---

## What these five have in common

- **Parameters live at the top.** Every scene can be resized by editing a
  handful of numbers, and derived values (`c = size / 2`, `cav_h = oh - floor + 5`)
  keep the geometry consistent.
- **Every cutter overshoots.** No cutter end cap is left coplanar with a face.
- **No kissing solids.** The bracket's upright and the stand's lip overlap
  their bases cleanly; the other parts are one solid minus cutters.
- **Millimetre scale, Z up, grounded at `z = 0`.** Ready for a slicer without
  half-height translation tricks.
- **`print` before `export`.** Metrics are the contract; the STL is the output.
- **Measured, not guessed.** All five scenes ran verbatim with the release
  binary, printed `"watertight": true`, and re-imported watertight with
  `millmesh info`.

For the language itself, see [DSL_GUIDE.md](DSL_GUIDE.md). For tolerance
tables, failure modes, and tool comparisons, see [FAQ.md](FAQ.md) and
[COMPARISON.md](COMPARISON.md).

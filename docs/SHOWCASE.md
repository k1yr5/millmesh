# Showcase — Five Parts an Agent Builds with millmesh

Five concrete, printable parts, each with a complete `.mm` scene and the
metrics you should expect. They progress from a two-boolean bracket to a
multi-cutout enclosure, and together they cover every primitive family except
`cone`, `torus`, `wedge`, and `revolve`.

> **How to read this page**
>
> - **Syntax:** The scenes use the canonical `.mm` surface (variables, method
>   chaining, `print`, `export`). The parser, tests, `examples/`, and README in
>   the repository are the source of truth for exact spelling; if anything here
>   differs, follow the code. See [DSL_GUIDE.md](DSL_GUIDE.md) for the language
>   tutorial.
> - **Numbers are approximate.** Volumes and surface areas below are **analytic
>   estimates** computed from the primitive dimensions (using exact regular
>   `n`-gon areas for tessellated cylinders and spheres). They were not
>   transcribed from a benchmark run. Real output tracks them closely for
>   volume and area; triangle and vertex counts after a boolean depend on how
>   the BSP splits faces and are therefore not predicted — read them from
>   `print(part)`.
> - **Running a scene:** Save it as `<name>.mm` and run it with the CLI (for
>   example `millmesh run <name>.mm`; check the README for the exact verb).
>   The `print` and `export` statements at the bottom do the rest.
> - **Verify before printing:** every scene here is designed to come out
>   `watertight: true`. If yours doesn't, see
>   [FAQ question 11](FAQ.md#11-my-boolean-result-has-artifacts-or-watertightfalse-what-now).

| # | Part | Primitives used | CSG calls | Expected volume | Bounding box (mm) |
|---|---|---|---|---:|---|
| 1 | [Mounting bracket](#1-mounting-bracket) | `box`, `cylinder` | union + 4 differences | ≈ 24.6 cm³ | 60 × 34 × 44 |
| 2 | [Phone stand](#2-phone-stand) | `extrude`, `box` | 1 difference | ≈ 263.3 cm³ | 72 × 84 × 74 |
| 3 | [Parametric dice](#3-parametric-dice) | `box`, `sphere` | 21 differences | ≈ 7.14 cm³ | 20 × 20 × 20 |
| 4 | [Vase via extrude](#4-vase-via-extrude) | `extrude` ×2 (scaled) | 1 difference | ≈ 103.6 cm³ | 68 × 68 × 90 |
| 5 | [Enclosure with cutouts](#5-enclosure-with-cutouts) | `box`, `cylinder` | 1 difference + 8 more | ≈ 35.8 cm³ | 90 × 64 × 30 |

---

## 1. Mounting bracket

**Prompt to an agent:** *"Design an L-bracket I can print: 60 mm wide, 6 mm
thick, 44 mm tall upright, 34 mm deep base, with two M4 clearance holes in the
base and two in the upright. Give me the STL and confirm it's watertight."*

**What it teaches:** laying a cylinder along Y with `.rotate`, overshooting
through-cutters, keeping union operands overlapping without flush faces
(the upright is 2 mm narrower than the base on each side and set 1 mm in from
the back edge), and naming derived dimensions.

```mm
// bracket.mm — L-bracket, 60 mm wide; two M4 holes in the base, two in the upright
w        = 60
d        = 34
t        = 6
up_w     = 56
up_d     = 6
up_h     = 44
up_y     = 11       // upright centre on Y: spans y = 8..14, inside the base
hole_r   = 2.3      // 4.6 mm clearance hole for M4
hole_seg = 32
eps      = 3        // cutter overshoot per side

// Base plate standing on z = 0 (x = -30..30, y = -17..17, z = 0..6)
base = box(w, d, t).translate(0, 0, t / 2)

// Upright (x = -28..28, y = 8..14, z = 0..44), overlapping the base
upright = box(up_w, up_d, up_h).translate(0, up_y, up_h / 2)
body = base.union(upright)

// Two vertical M4 holes through the base
bh1 = cylinder(hole_r, t + 2 * eps, hole_seg).translate( 20, -4, t / 2)
bh2 = cylinder(hole_r, t + 2 * eps, hole_seg).translate(-20, -4, t / 2)

// Two horizontal M4 holes through the upright: lay a Z cylinder along Y
hole_len = up_d + 2 * eps
uh1 = cylinder(hole_r, hole_len, hole_seg).rotate(90, 0, 0).translate( 18, up_y, 28)
uh2 = cylinder(hole_r, hole_len, hole_seg).rotate(90, 0, 0).translate(-18, up_y, 28)

part = body.difference(bh1).difference(bh2).difference(uh1).difference(uh2)

print(part)
export(part, "bracket.stl")
```

### Expected results (approximate, analytic)

| Metric | Expected | Derivation |
|---|---|---|
| `volume` | **≈ 24,612 mm³** (24.6 cm³) | base `60·34·6 = 12,240` + upright `56·6·44 = 14,784` − overlap `56·6·6 = 2,016` = `25,008`; minus four 32-gon holes of `r = 2.3`, `h = 6` (`≈ 99.1` mm³ each) |
| `surface_area` | ≈ 10,134 mm² | union surface `9,920` + four holes with net `≈ +53.5` mm² each |
| `bounding_box.size` | `[60, 34, 44]` mm | X −30…30, Y −17…17, Z 0…44 |
| `watertight` | `true` (expected) | closed boxes, clean overlaps, cutters overshoot into air |
| Export | `bracket.stl` | binary STL, millimetres; triangle count not predicted (BSP splits add faces) |

**Why four holes don't mean four hazards:** every cutter is longer than the
material it crosses by `eps` on each side, so no cutter cap is ever coplanar
with a bracket face. The upright's faces sit strictly inside the base footprint
in X and Y, so the union has no flush side faces.

**Next tweak:** change `up_h` to `60` and add a diagonal brace, or widen `hole_r`
to `2.9` for M5. Print upright with the base flat on the bed.

---

## 2. Phone stand

**Prompt to an agent:** *"Make a printable phone stand about 72 mm wide that
holds the phone at roughly 40° from vertical, with a lip so it doesn't slide
off and a cable notch in the lip. 3D print it."*

**What it teaches:** building a real part from **one extruded 2D profile** (no
risky coplanar unions), orienting it with two rotations, and cutting a single
clean notch with a box that overshoots every surface.

```mm
// stand.mm — 72 mm wide phone stand with raised lip and cable notch
// Side profile in XY (CCW): x = depth, back 0 -> front 84; y = height
profile = [
  [0, 0], [84, 0], [84, 16], [72, 16],
  [72, 8], [16, 74], [0, 74]
]
width   = 72
notch_w = 18
notch_d = 10
notch_h = 6
notch_z = 10

// Extrude along Z (width), then map: profile x -> depth (Y), profile y -> height (Z)
stand = extrude(profile, width).rotate(0, -90, 0).rotate(-90, 0, 0).translate(0, 0, 74)

// Cable notch: x in [-9, 9], depth 74..86 (front face at 84 + 2 mm overshoot), z 10..20
notch = box(notch_w, notch_d + 2, notch_h + 4).translate(0, 84 - notch_d / 2 + 1, notch_z + (notch_h + 4) / 2)

part = stand.difference(notch)

print(part)
export(part, "stand.stl")
```

### Expected results (approximate, analytic)

| Metric | Expected | Derivation |
|---|---|---|
| `volume` | **≈ 263,304 mm³** (263.3 cm³) | profile area `3,672` mm² × width `72` = `264,384`; minus notch `18 × 10 × 6 = 1,080` |
| `surface_area` | ≈ 28,816 mm² | `2 × 3,672` ends + perimeter `296.556` × `72` sides + notch net `+120` |
| `bounding_box.size` | `[72, 84, 74]` mm | X width, Y depth (0 = back, 84 = front), Z height |
| `watertight` | `true` (expected) | single extruded prism; notch box overshoots front and top and starts inside the lip (`y = 74`, not on a face) |
| Export | `stand.stl` | binary STL, millimetres; sits on the build plate at `z = 0`; triangle count not predicted |

**Geometry check:** the cradle low point is at depth 72, height 8; the incline
rises from there to depth 16, height 74 — `atan(66 / 56) ≈ 49.7°` from
horizontal, so a phone reclines about 40° from vertical. The lip rises to
`z = 16`, 8 mm above the cradle. The cable notch leaves a 10 mm sill under the
opening and removes `18 × 10 × 6` mm of lip, enough for a USB-C plug.

**Next tweak:** widen `notch_w` to `22`, raise the lip by editing the two `16`
values in `profile`, or raise `profile` width to `84` for a tablet stand.

---

## 3. Parametric dice

**Prompt to an agent:** *"Model a 20 mm six-sided die with recessed pips in the
standard 1–6 layout. I want the size and pip size as parameters so I can make a
16 mm version too."*

**What it teaches:** variables as a real parametric interface (`size`, `pip_r`,
`pip_off`), spherical dimples cut by spheres centred slightly outside each face
(so no sphere equator lies exactly in the face plane), and how a "simple" model
can still need 21 sequential differences.

```mm
// dice.mm — parametric D6 with spherical dimple pips
size    = 20        // edge length (mm); try 16 for a smaller die
pip_r   = 2.8       // dimple sphere radius
pip_off = 5         // pip centre offset from the face centre
embed   = 0.2       // sphere centres sit this far outside the face
seg     = 24        // sphere segments

d = size / 2 + embed    // 10.2 for a 20 mm die
o = pip_off             // 5
s = pip_r
n = seg

part = box(size, size, size)

// +Z face: 1
part = part.difference(sphere(s, n).translate(0, 0, d))

// -Z face: 6 (two columns of three)
part = part.difference(sphere(s, n).translate( o, -o, -d))
part = part.difference(sphere(s, n).translate( o,  0, -d))
part = part.difference(sphere(s, n).translate( o,  o, -d))
part = part.difference(sphere(s, n).translate(-o, -o, -d))
part = part.difference(sphere(s, n).translate(-o,  0, -d))
part = part.difference(sphere(s, n).translate(-o,  o, -d))

// +Y face: 2 (opposite corners)
part = part.difference(sphere(s, n).translate(-o, d,  o))
part = part.difference(sphere(s, n).translate( o, d, -o))

// -Y face: 5 (four corners + centre)
part = part.difference(sphere(s, n).translate( o, -d,  o))
part = part.difference(sphere(s, n).translate( o, -d, -o))
part = part.difference(sphere(s, n).translate(-o, -d,  o))
part = part.difference(sphere(s, n).translate(-o, -d, -o))
part = part.difference(sphere(s, n).translate( 0, -d,  0))

// +X face: 3 (diagonal)
part = part.difference(sphere(s, n).translate(d, -o, -o))
part = part.difference(sphere(s, n).translate(d,  0,  0))
part = part.difference(sphere(s, n).translate(d,  o,  o))

// -X face: 4 (four corners)
part = part.difference(sphere(s, n).translate(-d, -o, -o))
part = part.difference(sphere(s, n).translate(-d, -o,  o))
part = part.difference(sphere(s, n).translate(-d,  o, -o))
part = part.difference(sphere(s, n).translate(-d,  o,  o))

print(part)
export(part, "dice.stl")
```

### Expected results (approximate, analytic)

| Metric | Expected | Derivation |
|---|---|---|
| `volume` | **≈ 7,138 mm³** (7.14 cm³) | cube `8,000` minus 21 spherical caps, each `π·h²·(R − h/3)` with `R = 2.8`, `h = 2.6` → `41.06` mm³ per pip (analytic; tessellation trims a little) |
| `surface_area` | ≈ 2,846 mm² | cube `2,400` + 21 dimples × (`2πRh − πa²`) ≈ `+21.2` mm² each, opening radius `a ≈ 2.79` |
| `bounding_box.size` | `[20, 20, 20]` mm | −10…10 on every axis |
| `watertight` | `true` (expected) | 21 clean spherical cuts into flat faces |
| Export | `dice.stl` | binary STL; pip caps are 2.6 mm deep, openings ≈ 5.6 mm across; triangle count not predicted |

**Parametric check:** for a 16 mm die, set `size = 16`, `pip_off = 4`, keep
`pip_r = 2.4` or so; because `d = size / 2 + embed`, all 21 pip positions follow
automatically. Keep `pip_r + pip_off` comfortably below `size / 2` so dimples
never run into an edge.

**Printing note:** the pips are spherical dimples — they read as recessed dots
when printed with a 0.4 mm nozzle at 0.12–0.16 mm layers. If you want crisp
pips, raise `seg` to `32`; if the die feels too light, raise `size`.

---

## 4. Vase via extrude

**Prompt to an agent:** *"Design a faceted vase or pen pot about 90 mm tall
with an eight-lobed fluted profile, 3 mm floor and walls thick enough to print
in vase mode or with two perimeters. Use extrusion."*

**What it teaches:** a non-trivial concave polygon in `extrude` (ear clipping
handles the eight lobes), scaling a copy for the cavity, and reusing one
profile list for the outer body and the inner cut.

```mm
// vase.mm — 8-lobed faceted vase from an extruded star profile
// 16 vertices CCW: outer radius 34 mm at 0, 45, 90...; valley radius 29 mm at 22.5, 67.5...
profile = [
  [34, 0], [26.793, 11.098], [24.042, 24.042], [11.098, 26.793],
  [0, 34], [-11.098, 26.793], [-24.042, 24.042], [-26.793, 11.098],
  [-34, 0], [-26.793, -11.098], [-24.042, -24.042], [-11.098, -26.793],
  [0, -34], [11.098, -26.793], [24.042, -24.042], [26.793, -11.098]
]
height     = 90
cav_h      = 100     // taller than the vase so the cavity opens through the top
floor      = 3
wall_scale = 0.8     // cavity radii are 80 % of the outer profile

// Outer body on z = 0 (z = 0..90)
outer = extrude(profile, height).translate(0, 0, height / 2)

// Cavity: scale in XY only, then lift so its floor lands at z = 3 (cavity z = 3..103)
cavity = extrude(profile, cav_h).scale(wall_scale, wall_scale, 1).translate(0, 0, floor + cav_h / 2)

part = outer.difference(cavity)

print(part)
export(part, "vase.stl")
```

### Expected results (approximate, analytic)

| Metric | Expected | Derivation |
|---|---|---|
| `volume` | **≈ 103,599 mm³** (103.6 cm³) | outer area `3,018.61` mm² × `90` = `271,674.6`; cavity area `1,931.91` mm² × `87` (from z = 3 to 90) = `168,076.0` removed |
| `surface_area` | ≈ 39,829 mm² | outer sides `19,055`, rim `1,086.7`, bottom `3,018.6`, cavity floor `1,931.9`, cavity sides `14,736` |
| `bounding_box.size` | `[68, 68, 90]` mm | X and Y −34…34, Z 0…90 |
| `watertight` | `true` (expected) | both solids are extruded simple polygons; cavity overshoots the top by 13 mm |
| Export | `vase.stl` | binary STL, millimetres; triangle count not predicted |

**Wall thickness:** `6.8 mm` at the lobes (`34 − 0.8 × 34`), `5.8 mm` at the
valleys (`29 − 0.8 × 29`), `3 mm` floor. The octagonal lobes are 45° apart, so
the 16-gon reads as a crisp fluted vase rather than a smooth cylinder. Open
top, closed floor.

**Variations:** `wall_scale = 0.86` thins the walls to `≈ 4.8 / 4.1 mm`;
`height = 120` with `cav_h = 130` makes a taller vase; changing `floor` moves
the cavity automatically. For a rounder vase, generate a 12- or 16-lobe profile
from the same recipe instead of editing coordinates by hand.

---

## 5. Enclosure with cutouts

**Prompt to an agent:** *"Make an open-top project enclosure, 90 × 64 × 30 mm
outer, 2.5 mm walls, 3 mm floor. Add a 12 × 7 mm USB-C port on the front wall
centered 10 mm up, a 12 mm round button hole on the right wall at mid-height,
and four 3 × 30 mm vent slots in the floor. Export STL."*

**What it teaches:** a hollow shell via box-minus-box, port cutouts on different
faces (including rotating a cylinder onto the X axis), multiple vent slots,
and the value of overshooting every cutter.

```mm
// enclosure.mm — 90 x 64 x 30 mm vented open-top enclosure, 2.5 mm walls, 3 mm floor
ow      = 90
od      = 64
oh      = 30
wall    = 2.5
floor   = 3
eps     = 2

port_w  = 12
port_h  = 7
port_z  = 10

btn_r   = 6
btn_z   = 15
btn_seg = 32

slot_w  = 3
slot_l  = 30

// Outer block on z = 0 (x = -45..45, y = -32..32, z = 0..30)
outer = box(ow, od, oh).translate(0, 0, oh / 2)

// Cavity: 85 x 59 mm, starts at z = 3 and overshoots the top by 5 mm
cav_h  = oh - floor + 5
cavity = box(ow - 2 * wall, od - 2 * wall, cav_h).translate(0, 0, floor + cav_h / 2)
shell  = outer.difference(cavity)

// USB-C port through the +Y wall (cutter 2*eps deeper than the wall)
port = box(port_w, wall + 2 * eps, port_h).translate(0, od / 2, port_z)

// 12 mm button hole through the +X wall (Z cylinder laid along X)
button = cylinder(btn_r, wall + 2 * eps, btn_seg).rotate(0, 90, 0).translate(ow / 2, 0, btn_z)

// Four 3 x 30 mm vent slots through the 3 mm floor
slot1 = box(slot_w, slot_l, floor + 2 * eps).translate(-12, 0, floor / 2)
slot2 = box(slot_w, slot_l, floor + 2 * eps).translate( -4, 0, floor / 2)
slot3 = box(slot_w, slot_l, floor + 2 * eps).translate(  4, 0, floor / 2)
slot4 = box(slot_w, slot_l, floor + 2 * eps).translate( 12, 0, floor / 2)

part = shell.difference(port).difference(button).difference(slot1).difference(slot2).difference(slot3).difference(slot4)

print(part)
export(part, "enclosure.stl")
```

### Expected results (approximate, analytic)

| Metric | Expected | Derivation |
|---|---|---|
| `volume` | **≈ 35,824 mm³** (35.8 cm³) | outer `172,800` − cavity `85 × 59 × 27 = 135,405` = `37,395`; minus port `210`, 32-gon button hole `280.9`, four slots `1,080` |
| `surface_area` | ≈ 29,149 mm² | shell `29,281`; port net `−73`, button net `−130.7`, slots net `+72` |
| `bounding_box.size` | `[90, 64, 30]` mm | X −45…45, Y −32…32, Z 0…30 |
| `watertight` | `true` (expected) | every cutter spans the wall it crosses and overshoots into air or the cavity |
| Export | `enclosure.stl` | binary STL, millimetres; **open-top shell** (lid/base plate not included); triangle count not predicted |

**Reading the cavity math:** the cavity cutter is 85 × 59 × 32 centred at
`z = 19`, so it spans `z = 3…35`. The part above `z = 30` is outside the outer
box, which is why only `27` mm of cutter height removes material. The 5 mm
overshoot guarantees no cutter face is coplanar with the open top.

**Mating parts:** the open top takes a simple 90 × 64 × 3 mm lid
(`box(90, 64, 3).translate(0, 0, 31.5)` exported separately) or a lid with a
2.4 mm lip that drops into the 85 × 59 mm opening, with `0.3` mm clearance per
side if you want a slip fit. Keep the lid in its own `.mm` file, as one STL per
printed part.

**Next tweak:** shift `port_z` to `12`, swap `port_w`/`port_h` for a micro-USB
opening, or add slots by copying a `slot` line with a new X offset.

---

## What these five have in common

- **Parameters live at the top.** Every scene can be resized by editing a
  handful of numbers, and derived values (`d = size / 2 + embed`,
  `cav_h = oh - floor + 5`) keep the geometry consistent.
- **Every cutter overshoots.** No cutter end cap is left coplanar with a face.
- **No kissing solids.** The bracket's union overlaps; everything else is one
  solid minus cutters.
- **Millimetre scale, Z up, flat base at `z = 0`.** Ready for a slicer.
- **`print` before `export`.** Metrics are the contract; the STL is the output.

For the language itself, see [DSL_GUIDE.md](DSL_GUIDE.md). For tolerance
tables, failure modes, and tool comparisons, see [FAQ.md](FAQ.md) and
[COMPARISON.md](COMPARISON.md).

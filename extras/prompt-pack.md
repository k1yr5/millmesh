# millmesh Prompt Pack: 40 Modeling Jobs for Coding Agents

Forty natural-language briefs you can hand to a coding agent that has millmesh available through its CLI, MCP server, or `.mm` scene DSL. Each prompt describes a real part in plain language, gives suggested starting dimensions in millimetres, and names the CSG operations the job needs.

---

## How to use this pack

- **Paste one prompt at a time.** You can add a line such as: *"Use millmesh for all geometry. Before exporting, report volume, bounding box, triangle count, and the watertight flag."* The prompts already end with a reporting request; keep it.
- **Millimetres throughout.** 1 model unit = 1 mm. Every dimension here is a starting point for a common real-world part. Replace them with your own measurements, and tell the agent to expose them as named parameters so variants are cheap.
- **CSG shorthand used below:** `union` adds material (merge solids), `difference` removes material (pockets, holes, cutouts), `intersection` keeps only overlapping volume (trimming a shape to another). Transforms and repeated copies are used everywhere and are called out only where repetition is the point.
- **Clearances** follow [print-tolerances.md](print-tolerances.md): roughly 0.2–0.3 mm per side for a slip fit on FDM, 0.4–0.5 mm per side for a free fit, and 0.05–0.15 mm interference per side for a press fit. Treat every fit number as a starting point and verify with a printed coupon (prompt 38).
- **Stay inside millmesh 0.1.0.** The engine offers `box`, `sphere`, `cylinder`, `cone`, `torus`, `wedge`, `extrude` (also called `prism`, with concave polygons allowed), and `revolve` (closed `(r, z)` profile), plus transforms, `union`, `difference`, `intersection`, measurements, and STL/OBJ export. It has no fillets, chamfers-as-an-operation, threads, text, or dedicated gear generator. The prompts therefore ask for chamfers built from angled cuts, tapered teeth built from boxes, and threads represented by clearance bores, pilot holes, or heat-set insert bosses.
- **Coplanar cuts are the usual source of trouble.** When a cutter passes through a wall, have it overshoot by 0.5–1 mm instead of stopping flush, and avoid cuts exactly tangent to curved faces.
- **Coordinates stay in the millimetre range.** Roughly 0.1 to 1000 mm keeps the CSG tolerances happy; very large gears or very fine features may need to be modelled in a comfortable range and scaled at the end.

### What's inside

| Category | Prompts | Typical CSG work |
| --- | --- | --- |
| A. Enclosures & cases | 1–8 | Shell = block minus cavity, plus bosses and lips, minus ports, vents, and screw holes |
| B. Brackets & mounts | 9–16 | Plates and ribs unioned, then drilled; triangular ribs trimmed by intersection |
| C. Adapters & bushings | 17–22 | Revolved or stacked spigots unioned, bores subtracted, hex flats cut by intersection |
| D. Stands & holders | 23–28 | Unioned frames and angled backs, arrays of slots and holes subtracted |
| E. Gears & mechanical parts from primitives | 29–34 | Root cylinders plus repeated tooth blocks, then bores, keyways, and lightening holes |
| F. Cutouts, hole arrays & print-ready parts | 35–40 | Repeated cutters subtracted from plates; coupons and snap clips for calibrating fits |

---

## A. Enclosures & cases

Enclosures are the classic "shell minus cavity, plus bosses, minus cutouts" job. Keep wall thickness and fit clearances as parameters, and make cutters overshoot the wall so no face is left zero-thickness.

### 1. Raspberry Pi 5 vented enclosure

```text
Using millmesh, model a two-part vented enclosure for a Raspberry Pi 5: a 91 x 62 x 30 mm outer box with 2.5 mm walls and a 1.5 mm lid recess. Hollow the inside to fit the 85 x 56 mm board, add four standoff bosses 6 mm in diameter and 5 mm tall with 2.2 mm pilot holes for M2.5 self-tapping screws, and cut matching 2.8 mm clearance holes in the lid. Cut a vent array of 3 x 20 mm slots on 6 mm centres across the lid, and cut side openings for the gigabit Ethernet jack (18 x 15 mm), the USB-C power port (10 x 4 mm), two USB-A ports (14 x 6 mm), two micro-HDMI ports (12 x 5 mm), and a 12 x 3 mm microSD slot. Add two 3 mm alignment pegs and matching holes so the lid registers on the base. Keep wall thickness, clearances, and vent size parametric, check that both parts are watertight, and report each part's volume and bounding box.
```

- **Suggested dimensions:** Outer 91 × 62 × 30 mm; walls 2.5 mm; lid 2.5 mm thick with 1.5 mm lip; board 85 × 56 mm; standoffs Ø 6 × 5 mm with Ø 2.2 mm pilots; lid holes Ø 2.8 mm; vent slots 3 × 20 mm; port openings as listed; alignment pegs Ø 3 × 4 mm.
- **CSG ops needed:** `union` (walls, floor, standoffs, pegs, lid), `difference` (cavity, lid recess, vents, port cutouts, pilot and clearance holes).

### 2. Snap-fit project box

```text
Model a lidded project box, 80 x 60 x 35 mm outside, with 2.5 mm walls, a 3 mm base, and a lid that closes with four cantilever snap tabs (two on each long side) instead of screws. Give the lid a 1.5 mm locating lip that sits inside the base wall with 0.25 mm clearance per side. Size each snap beam about 1.2 mm thick and 12 mm long with a 0.6 mm undercut, a 45-degree lead-in chamfer, and 0.8 mm of room behind the latch so the beam can flex. Do not use fillets; build chamfers and angled faces with angled cuts. Keep wall thickness, lip clearance, and snap dimensions as parameters, confirm that both parts are watertight, and report each part's volume and bounding box.
```

- **Suggested dimensions:** Outer 80 × 60 × 35 mm; walls 2.5 mm; floor 3 mm; lid lip 1.5 mm thick × 4 mm deep, 0.25 mm clearance per side; 4 snap beams 1.2 × 12 mm, 0.6 mm undercut, 45° lead-in; latch ledge 1 mm; 0.8 mm relief behind each beam.
- **CSG ops needed:** `union` (box shell, lid, lip, tabs), `difference` (cavity, lip clearance groove, latch ledges and relief pockets, lead-in chamfers cut with rotated boxes).

### 3. DIN-rail enclosure for a buck converter

```text
Model a vented DIN-rail housing for a 60 x 40 x 22 mm DC-DC buck converter module: a 70 x 50 x 30 mm body with 2.2 mm walls, a 2 mm base, and a clip-on foot on the back that grips a 35 mm top-hat rail. Cut a 16 x 10 mm window over the terminal blocks on each end, a louver array of five 2.5 x 18 mm slots on the top and five on the bottom, and two 2.8 mm mounting holes in diagonally opposite corners of the base. Make the rail foot 44 mm wide, 16 mm deep, with 1.5 mm thick lips and a 0.3 mm clearance gap so it snaps onto the rail. Report watertightness, volume, and bounding box for the housing.
```

- **Suggested dimensions:** Body 70 × 50 × 30 mm; walls 2.2 mm; base 2 mm; terminal windows 16 × 10 mm on both ends; vents 5 × (2.5 × 18 mm) top and bottom; mounting holes 2 × Ø 2.8 mm; DIN foot 44 × 16 mm, lips 1.5 mm thick, 0.3 mm clearance gap, sized for 35 mm top-hat rail (35 mm wide, 7.5 mm tall).
- **CSG ops needed:** `union` (shell walls, base, bosses, DIN-rail foot), `difference` (cavity, terminal windows, vent slots, mounting holes, lip clearance gap).

### 4. Three-cell 18650 battery tray

```text
Design a holder tray for three 18650 lithium cells standing upright in a row: a 66 x 24 x 23 mm block with three cylindrical pockets 19.2 mm in diameter and 21 mm deep on 21 mm centres, leaving 2 mm walls and a 2 mm floor. Cut two 8 x 3 mm terminal slots through the floor of each pocket and a 3 mm wide, 6 mm deep finger notch in the front wall of each pocket so cells can be gripped. Add four 6 mm diameter, 2.5 mm tall corner feet. Check that every pocket is fully enclosed and the mesh is watertight, then report volume and bounding box.
```

- **Suggested dimensions:** Block 66 × 24 × 23 mm; 3 pockets Ø 19.2 × 21 mm deep on 21 mm centres (for Ø 18.6 × 65 mm cells); walls 2 mm; floor 2 mm; terminal slots 6 × (8 × 3 mm); finger notches 3 × (6 mm wide × 3 mm deep); feet 4 × Ø 6 × 2.5 mm.
- **CSG ops needed:** `union` (block, feet), `difference` (cell pockets, terminal slots, finger notches).

### 5. Wall-mounted keypad enclosure with display window

```text
Model a wall-mount enclosure for a 72 x 56 mm keypad-and-display module: 100 x 140 x 25 mm outside with 3 mm walls, a 4 mm front face, and a 2.5 mm raised bezel around a 38 x 18 mm display window positioned 75 mm from the bottom edge, plus a 44 x 34 mm keypad opening below it. Cut two 20 mm long keyhole mounting slots (4 mm wide with 8 mm round ends) in the 5 mm thick back plate, and add four interior corner bosses 7 mm in diameter with 4.0 mm x 7 mm deep holes for M3 heat-set inserts so the lid can be screwed on. Give the lid a 1.5 mm locating lip with 0.25 mm clearance per side. Report watertightness, volume, and bounding box for the body and the lid.
```

- **Suggested dimensions:** Outer 100 × 140 × 25 mm; walls 3 mm; front 4 mm; display window 38 × 18 mm at 75 mm from bottom; raised bezel 2.5 mm tall; keypad opening 44 × 34 mm; back plate 5 mm with 2 keyhole slots 4 mm wide × 20 mm long; 4 bosses Ø 7 mm with Ø 4.0 × 7 mm insert holes; lid lip 1.5 mm thick, 0.25 mm clearance per side.
- **CSG ops needed:** `union` (body walls, front face, bezel, bosses, lid, lip), `difference` (cavity, display window, keypad opening, keyholes, insert holes, lid recess).

### 6. Weatherproof junction box with gasket groove

```text
Model a rectangular junction box with a gasketed lid: 120 x 80 x 55 mm outside, 3 mm walls, a 3 mm floor, and a flat 10 mm wide lid flange. Cut a continuous O-ring gasket groove 2.5 mm wide and 2 mm deep into the flange, centred on the wall line; build the groove cutter as a closed rectangular ring. In the walls cut eight 8.2 mm cable-gland holes (two per side) with 4 mm of surrounding wall, and at the four corners cut 4.5 mm M4 clearance holes in the flange with matching 9 mm bosses inside the box. Add two mounting ears on the back, each 12 mm wide, 10 mm deep, 6 mm thick, with a 5.5 mm hole. The groove must be a closed loop; keep its width, depth, and position parametric and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Box 120 × 80 × 55 mm; walls 3 mm; floor 3 mm; lid flange 10 mm wide; gasket groove 2.5 mm wide × 2 mm deep, closed loop centred on the wall line; cable-gland holes 8 × Ø 8.2 mm (two per side, 4 mm wall around); lid screws 4 × Ø 4.5 mm with Ø 9 mm bosses; mounting ears 12 × 10 × 6 mm with Ø 5.5 mm holes; lid 3 mm thick.
- **CSG ops needed:** `union` (walls, floor, flange, bosses, ears, lid), `difference` (cavity, ring-shaped gasket groove, gland holes, screw holes, ear holes).

### 7. USB-C hub case with port cutouts

```text
Model a slim slide-together case for a 100 x 32 x 12 mm USB-C hub PCB: 110 x 40 x 16 mm outside, 1.8 mm walls, 1.5 mm top and bottom, with a 1.5 mm locating lip and 0.25 mm clearance per side where the top sleeve slides over the bottom tray. Cut a 12 x 5 mm USB-C host port opening and a 12 x 4 mm power-delivery port opening in one end, four 14 x 6 mm USB-A port openings along the long side on 16 mm centres, and a 3 mm LED window in the top. Add four 2.8 mm screw holes with 5 mm bosses at the corners of the tray and matching holes in the sleeve if the fit is too loose to stay closed. Report watertightness, volume, and bounding box for both halves.
```

- **Suggested dimensions:** Outer 110 × 40 × 16 mm; walls 1.8 mm; top and bottom 1.5 mm; sleeve overlap lip 1.5 mm, 0.25 mm clearance per side; USB-C openings 12 × 5 mm and 12 × 4 mm; USB-A openings 4 × (14 × 6 mm) on 16 mm centres; LED window 3 mm; 4 bosses Ø 5 mm with Ø 2.8 mm holes.
- **CSG ops needed:** `union` (tray and sleeve walls, lips, bosses), `difference` (inner pocket, port openings, LED window, screw holes, clearance grooves).

### 8. Two-part clamshell for a handheld sensor

```text
Design a two-part clamshell enclosure for a handheld sensor with a 68 x 118 mm PCB and a 16 mm tall battery: 74 x 124 x 28 mm outside, 2 mm walls, and a 1.2 mm thick, 4 mm deep parting lip. In the top half put four 3.4 mm M3 clearance holes with 6.2 mm diameter, 3.2 mm deep counterbores for socket heads; in the bottom half put four 6.5 mm bosses with 2.6 mm self-tapping pilot holes aligned to them. Cut a 14 x 14 mm sensor window in the top face and a 12 x 6 mm cable opening in the bottom end wall. Add two 3 mm alignment pins and matching 3.4 mm holes across the seam, and give the lip 0.25 mm clearance per side. Keep wall thickness, lip clearance, and hole sizes parametric and report both parts' watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Outer 74 × 124 × 28 mm; walls 2 mm; lip 1.2 mm thick × 4 mm deep, 0.25 mm clearance per side; M3 clearance holes 4 × Ø 3.4 mm with Ø 6.2 × 3.2 mm counterbores; bosses 4 × Ø 6.5 mm with Ø 2.6 mm pilots; sensor window 14 × 14 mm; cable opening 12 × 6 mm; alignment pins 2 × Ø 3 × 5 mm with Ø 3.4 mm holes.
- **CSG ops needed:** `union` (both shells, bosses, pins), `difference` (inner cavities, lip clearance, sensor window, cable opening, clearance holes, counterbores, pilot holes, alignment holes).

---

## B. Brackets & mounts

Brackets are unions of plates, ribs, and gussets, followed by holes. Trim triangular gussets and angled faces with `intersection` so they meet the plates cleanly.

### 9. Shelf L-bracket with gusset

```text
Model an L-bracket for a 200 mm deep shelf: two legs, each 80 mm long, 60 mm wide, and 4 mm thick, meeting at a right angle, with two triangular gussets 3 mm thick and 30 mm on each leg joining them at the inner corner. Drill two 5.5 mm wall-mounting holes and two 4.5 mm shelf holes in each leg, set 12 mm from the edges and spaced 40 mm apart. Add 0.5 mm chamfers on the outer corners using angled cuts, not fillets. Keep leg length, width, thickness, gusset size, and hole pattern parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Legs 80 × 60 × 4 mm; gussets 2 × (3 mm thick, 30 mm legs, 60 mm long); holes 2 × Ø 5.5 mm and 2 × Ø 4.5 mm per leg, 12 mm edge distance, 40 mm spacing; edge chamfers 0.5 mm.
- **CSG ops needed:** `union` (legs, gussets), `difference` (holes, chamfer cuts), `intersection` (trim the triangular gussets to the corner).

### 10. Tripod camera bracket

```text
Model a camera bracket that mounts to a tripod with a 1/4-20 screw: a 45 x 35 x 6 mm base plate with a central 16 mm diameter, 12 mm tall boss that carries a 9.2 mm diameter, 12 mm deep hole for a 1/4-20 heat-set insert (use the hole size your insert datasheet gives; 9.2 mm suits common brass inserts). Add a 35 mm wide, 30 mm tall, 5 mm thick upright plate at the rear with two 4.5 mm M4 camera-plate holes spaced 20 mm apart vertically, and join the upright to the base with two 3 mm thick side ribs. Do not model threads; the insert provides them. Keep every hole, boss, and thickness parametric and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base 45 × 35 × 6 mm; tripod boss Ø 16 × 12 mm with Ø 9.2 mm × 12 mm insert hole (verify against your 1/4-20 insert); upright 35 × 30 × 5 mm with 2 × Ø 4.5 mm holes on 20 mm centres; side ribs 2 × 3 mm thick.
- **CSG ops needed:** `union` (base, boss, upright, ribs), `difference` (insert hole, camera-plate holes), `intersection` optional (trim ribs to right triangles).

### 11. VESA monitor wall bracket adapter

```text
Model a VESA adapter plate that converts a 75 x 75 mm monitor pattern to a 100 x 100 mm wall pattern: a 130 x 130 x 5 mm square plate with four 4.5 mm M4 holes on a 75 mm square and four 4.5 mm holes on a 100 mm square, plus a central 40 x 40 mm cable pass-through with its corners cut off at 45 degrees. Chamfer all four plate corners with 8 mm angled cuts (no fillets). Keep the plate size, both hole patterns, and the cutout size parametric, and add a 30 x 30 x 16 mm stiffening block on the wall-facing side only if it clears every hole. Report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Plate 130 × 130 × 5 mm; 4 × Ø 4.5 mm on a 75 mm square; 4 × Ø 4.5 mm on a 100 mm square; central cutout 40 × 40 mm with 8 mm corner cuts; plate corner chamfers 8 mm; optional stiffener 30 × 30 × 16 mm.
- **CSG ops needed:** `union` (plate, optional stiffener), `difference` (8 holes, central cutout, corner and cutout chamfer cuts), `intersection` optional (trim the plate outline from a chamfered extruded polygon).

### 12. Pipe clamp bracket for 25 mm conduit

```text
Model a split pipe clamp for a 25 mm conduit as two matching 180-degree halves. Closed, the collar is 34 mm outside diameter, 26.5 mm inside diameter (0.75 mm clearance per side), and 25 mm wide. Each half has two 20 x 12 x 5 mm clamping ears at the split line: one ear carries a 4.5 mm M4 clearance hole, the other carries a 5.7 mm across-flats hex nut trap 3.2 mm deep. Add a 25 mm long, 20 mm wide, 4 mm thick mounting stem to one half with a 5.5 mm hole through its face. Keep the pipe diameter, wall thickness, gap, ear size, and stem size parametric, and report watertightness, volume, and bounding box for each half.
```

- **Suggested dimensions:** Collar OD 34 mm, ID 26.5 mm, width 25 mm, split into two 180° halves; ears 4 × (20 × 12 × 5 mm); M4 clearance Ø 4.5 mm and M4 nut trap 5.7 mm AF × 3.2 mm deep; stem 25 × 20 × 4 mm with Ø 5.5 mm hole.
- **CSG ops needed:** `union` (half rings, ears, stem), `difference` (bore, bolt holes, nut traps, stem hole), `intersection` (trim ring halves along the split plane).

### 13. Corner brace with rib

```text
Model an inside corner brace for a 40 mm timber frame: two arms 40 mm long, 30 mm wide, and 3 mm thick meeting at a right angle, joined by a 3 mm thick triangular rib with 30 mm legs centred across the 30 mm width. Put two 4.5 mm screw holes on 20 mm centres along the centre line of each arm, 10 mm from the free end. Keep arm length, width, thickness, rib size, and hole spacing parametric, and make sure the rib and arms form one watertight solid. Report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Arms 40 × 30 × 3 mm; rib 3 mm thick, 30 mm legs (right-triangle prism, 3 mm thick); holes 4 × Ø 4.5 mm, 20 mm centres, 10 mm from free ends.
- **CSG ops needed:** `union` (arms, rib), `difference` (screw holes), `intersection` (shape the triangular rib as a prism clipped to the corner).

### 14. NEMA 17 stepper motor mount plate

```text
Model a flat motor mount plate for a NEMA 17 stepper: a 60 x 60 x 6 mm plate with all four corners chamfered 6 mm, a central 22.3 mm pilot bore, four 3.4 mm M3 motor holes on a 31 mm square, and four 4.5 mm mounting holes on a 50 mm square. Keep the plate outline, bore, and both hole patterns parametric, generate each four-hole pattern by repetition, and make sure no hole breaks into another. Report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Plate 60 × 60 × 6 mm with 6 mm corner chamfers; pilot bore Ø 22.3 mm; motor holes 4 × Ø 3.4 mm on a 31 mm square; mounting holes 4 × Ø 4.5 mm on a 50 mm square.
- **CSG ops needed:** `difference` (pilot bore, 8 holes, corner chamfer cuts), `intersection` optional (use a chamfered octagonal outline as the plate blank).

### 15. Pegboard hook set

```text
Model a pegboard hook set for a board with 6 mm holes on 25 mm centres. The single hook has a 5.5 mm diameter, 30 mm long peg with a 2 mm lead-in chamfer, a 14 mm diameter, 3 mm thick flange, and a 35 mm long, 8 mm wide, 4 mm thick hook arm that turns up 10 mm at its tip. The double hook is the same design with two pegs 25 mm apart and a 60 mm long arm. Size the pegs at 5.5 mm so they slip into the 6 mm holes with about 0.25 mm clearance per side. Keep peg diameter, arm length, and tip height parametric, report watertightness, volume, and bounding box for both hooks, and generate the two versions from one parameterised definition if your workflow allows it.
```

- **Suggested dimensions:** Pegs Ø 5.5 × 30 mm with 2 mm lead-in chamfer (for Ø 6 mm board holes); flange Ø 14 × 3 mm; arm 35 × 8 × 4 mm (single) or 60 × 8 × 4 mm (double); upturned tip 10 mm tall; double-hook peg spacing 25 mm.
- **CSG ops needed:** `union` (pegs, flange, arm, tip), `difference` (lead-in chamfers, peg seats), `intersection` optional (angled cut for the upturned tip).

### 16. Two-prong action-camera mount

```text
Model a two-prong mount with a GoPro-style layout: a 30 x 20 x 5 mm base block with two 3.4 mm M3 mounting holes 15 mm apart, and two prongs rising from it. Each prong is 3 mm thick, 20 mm deep, and 15 mm tall, separated from its twin by a 3.6 mm gap, with a 5.2 mm pivot hole through both prongs on a common axis 8 mm below their top edge. Chamfer the prong tips with 3 mm angled cuts instead of rounded corners. Keep prong thickness, gap, hole position, and base size parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Prongs 2 × (3 mm thick × 20 mm deep × 15 mm tall), gap 3.6 mm; pivot holes Ø 5.2 mm, 8 mm below the top edge; base 30 × 20 × 5 mm with 2 × Ø 3.4 mm holes 15 mm apart; tip chamfers 3 mm.
- **CSG ops needed:** `union` (prongs, base), `difference` (pivot holes, M3 holes, tip chamfer cuts).

---

## C. Adapters & bushings

Adapters are mostly hollow bodies of revolution: stack cones and cylinders for the outside, subtract the bore for the inside, and use `intersection` for hex flats and wrench grips. Fits between printed spigots and hoses or ports are friction fits, so keep diameters parametric and test them.

### 17. Stepped hose adapter, 32 mm to 25 mm

```text
Model a stepped hose adapter that joins a 32 mm inside-diameter hose to a 25 mm inside-diameter hose: a 44 mm long body with two barbed spigots, the larger 32.5 mm outside diameter and 20 mm long for the 32 mm hose, the smaller 25.5 mm outside diameter and 20 mm long for the 25 mm hose, separated by a 40 mm diameter, 4 mm thick centre flange. Cut a continuous 20 mm through-bore. Add two 1.5 mm tall barb rings with 45-degree lead-ins on each spigot, spaced 6 mm apart. Build the barbs as short cone rings or revolved rings, keep every spigot diameter and length parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Overall length 44 mm; large spigot Ø 32.5 × 20 mm; small spigot Ø 25.5 × 20 mm; centre flange Ø 40 × 4 mm; through-bore Ø 20 mm; 2 barb rings per spigot, 1.5 mm tall with 45° lead-in, 6 mm spacing.
- **CSG ops needed:** `union` (spigots, flange, barb rings), `difference` (through-bore); `revolve` is an alternative way to build the body and barbs.

### 18. Flanged bushing: 608 bearing bore to 6 mm shaft

```text
Model a flanged bushing that adapts a 608 ball bearing (8 mm bore, 22 mm outside diameter) to a 6 mm shaft: a 22 mm long sleeve with an 8.05 mm outside diameter to press into the bearing bore and a 6.3 mm inside diameter so the 6 mm shaft turns with light running clearance. Add a 1.5 mm thick flange at one end that starts as a 14 mm diameter disc and is trimmed to a hexagon 12 mm across flats by intersecting it with a hexagonal prism. Keep the bore, outside diameter, and length parametric, note in the comments that the press fit should be checked with a printed coupon, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Sleeve OD 8.05 mm, ID 6.3 mm, length 22 mm; flange 14 mm round trimmed to 12 mm hex across flats × 1.5 mm thick.
- **CSG ops needed:** `union` (sleeve, flange), `difference` (through-bore), `intersection` (trim the flange to a hexagon).

### 19. Hex reducer bushing, 12 mm to 8 mm spigots

```text
Model a hex reducer bushing that steps a 12 mm bore down to an 8 mm bore: a 16 mm tall hexagonal body 17 mm across flats (intersect a 19.6 mm round bar with a hexagonal prism), with a 12.3 mm diameter, 10 mm long spigot on one end and an 8.2 mm diameter, 10 mm long spigot on the other, and a 5.5 mm through-bore. The 12.3 mm spigot is sized for a press fit into a nominal 12 mm bore and the 8.2 mm spigot for a firm press into a nominal 8 mm bore; keep both diameters and lengths parametric so they can be tuned after a test print. Cut 1 mm x 45-degree lead-in chamfers on the ends of both spigots using cone-shaped cuts, then report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Hex body 17 mm across flats × 16 mm tall (circumscribed Ø 19.6 mm); spigots Ø 12.3 × 10 mm and Ø 8.2 × 10 mm; through-bore Ø 5.5 mm; lead-in chamfers 1 × 45°; overall length 36 mm.
- **CSG ops needed:** `union` (hex body, spigots), `difference` (through-bore, spigot lead-in chamfers), `intersection` (trim the body to a hexagon).

### 20. Dust-port adapter, 35 mm tool port to 58 mm shop-vac hose

```text
Model a tapered dust-port adapter that connects a 35 mm outside-diameter tool port to a 58 mm inside-diameter shop-vac hose. Make it a 50 mm long hollow cone: the tool end is 35.6 mm inside diameter and 40.6 mm outside diameter (slips over the 35 mm port), the hose end is 53.4 mm inside diameter and 58.4 mm outside diameter (fits inside the 58 mm hose), and the wall stays a uniform 2.5 mm thick. Add a 64 mm diameter, 4 mm thick flange at the midpoint, two 2 mm tall retaining ridges around the outside of each end, and two 1.5 mm tall barb ridges around the inside of the hose end. Keep both end diameters, wall thickness, and length parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Length 50 mm; tool end ID 35.6 mm / OD 40.6 mm; hose end ID 53.4 mm / OD 58.4 mm; wall 2.5 mm; midpoint flange Ø 64 × 4 mm; outside retaining ridges 2 mm tall at both ends; 2 inside barbs 1.5 mm tall at the hose end.
- **CSG ops needed:** `union` (outer cone, flange, retaining ridges, barbs), `difference` (inner cone bore), `intersection` optional (trim the cone to length).

### 21. Two-piece desk cable grommet for an 80 mm hole

```text
Model a two-piece desk cable grommet for an 80 mm hole in a 20 to 30 mm thick desktop. The outer body is a 92 mm diameter, 4 mm thick top flange with a 79 mm outside diameter, 24 mm long sleeve (0.5 mm clearance per side in the 80 mm hole) and a 72 mm through-bore. The inner insert is a 71.5 mm diameter, 3 mm thick disc with two 30 mm cable openings centred 17 mm either side of the middle, held in place by three 0.5 mm tall snap bumps that sit in a matching 3 mm wide groove inside the sleeve. Keep the desk-hole diameter, sleeve length, and cable-opening diameters parametric, report watertightness for both pieces, and give volume and bounding box for each.
```

- **Suggested dimensions:** Desk hole Ø 80 mm, desktop 20–30 mm; flange Ø 92 × 4 mm; sleeve OD 79 mm × 24 mm long; bore Ø 72 mm; insert disc Ø 71.5 × 3 mm with 2 × Ø 30 mm holes at ±17 mm; 3 snap bumps 0.5 mm tall into a 3 mm × 0.5 mm groove.
- **CSG ops needed:** `union` (flange, sleeve, insert disc, snap bumps), `difference` (bore, cable openings, snap groove, underside clearance cuts).

### 22. Hex wrench-flat spigot adapter

```text
Model a stepped spigot adapter that joins a 22 mm inside-diameter flexible hose to a 28 mm inside-diameter port without threads: a 56 mm long body with a 22.5 mm diameter, 22 mm long barbed spigot on one end (two 1.2 mm tall barb rings with 45-degree lead-ins), a 28.3 mm diameter, 18 mm long spigot on the other end with two 0.8 mm tall sealing ridges, and a 38 mm diameter, 6 mm thick centre flange trimmed to a hexagon 32 mm across flats by intersection. Cut a 16 mm straight through-bore. Keep every spigot diameter, length, and ridge size parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Length 56 mm; hose spigot Ø 22.5 × 22 mm with 2 barb rings 1.2 mm tall; port spigot Ø 28.3 × 18 mm with 2 sealing ridges 0.8 mm tall × 1.0 mm wide; centre flange Ø 38 round trimmed to 32 mm hex across flats × 6 mm thick; through-bore Ø 16 mm.
- **CSG ops needed:** `union` (spigots, flange, ridges, barbs), `difference` (through-bore, barb lead-ins), `intersection` (trim the flange to a hexagon).

---

## D. Stands & holders

Stands combine a stable base, an angled or upright support, and retaining features. Angles are easiest to build as a slanted slab cut from a larger box with a rotated box.

### 23. Phone stand with cable slot

```text
Model a desk phone stand: an 80 x 100 x 8 mm base with a 20 mm wide cable slot cut from the front edge to the centre, and a back support 80 mm wide, 70 mm tall, and 6 mm thick leaning 20 degrees back from vertical. Add a 12 mm tall, 8 mm thick front lip at the front of the cradle so a phone up to 12 mm thick rests between the lip and the back support. Build the leaned back from a rotated box and trim it to height with an angled cut; do not use fillets. Keep the back angle, lip height, cradle gap, and base size parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base 80 × 100 × 8 mm; cable slot 20 mm wide × 40 mm long; back 80 × 70 × 6 mm at 20° from vertical; cradle gap 13 mm; front lip 80 × 8 × 12 mm.
- **CSG ops needed:** `union` (base, slanted back, front lip), `difference` (cable slot, angled trim cuts), `intersection` optional (trim the back slab to an angled prism).

### 24. Headphone stand with weighted base

```text
Model a headphone stand: a 110 mm diameter, 14 mm tall cylindrical base with a 100 mm diameter, 3 mm deep pocket in its underside for a steel weight disc, a 22 mm diameter, 240 mm tall post rising from the centre, and a top bar 90 mm wide, 30 mm deep, and 10 mm thick with two 25 mm tall, 8 mm thick upturned end hooks that keep the headphones from sliding off. Chamfer the top outer edges of the bar and hooks with 2 mm angled cuts. Add a 12 mm wide, 6 mm deep cable notch cut across one side of the base. Keep base, post, bar, and hook sizes parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base Ø 110 × 14 mm; weight pocket Ø 100 × 3 mm deep; post Ø 22 × 240 mm; top bar 90 × 30 × 10 mm; end hooks 25 mm tall × 8 mm thick; cable notch 12 mm wide × 6 mm deep; 2 mm chamfers.
- **CSG ops needed:** `union` (base, post, top bar, end hooks), `difference` (weight pocket, cable notch, chamfer cuts), `intersection` optional (shape hooks from wedges).

### 25. Tablet or e-reader easel stand

```text
Model an easel stand for a tablet or e-reader: a 140 mm wide, 100 mm deep, 10 mm thick base with three 12 mm wide, 10 mm deep support grooves running across its full width at 25, 45, and 65 mm from the back edge, each with a 15 mm tall, 6 mm thick front lip on its front side. Add a 140 mm wide, 150 mm tall, 6 mm thick back rest tilted 20 degrees back from vertical along the rear edge. Build the tilted back from a rotated box, make sure it merges with the base into one watertight solid, keep slot spacing, tilt angle, and lip height parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base 140 × 100 × 10 mm; 3 grooves 12 mm wide × 10 mm deep at 25, 45, 65 mm from the rear edge; front lips 15 mm tall × 6 mm thick; back rest 140 × 150 × 6 mm at 20° from vertical.
- **CSG ops needed:** `union` (base, lips, tilted back), `difference` (grooves, back-trim cuts, optional corner chamfers), `intersection` optional (trim the back rest slab).

### 26. Wall-mounted tool rack

```text
Model a wall-mounted screwdriver and tool rack: a 200 x 60 x 6 mm back plate, a 200 x 35 x 6 mm shelf projecting from the bottom edge, and seven 3 mm thick, 20 mm tall, 28 mm deep dividers standing on the shelf at 25 mm centres to form six 22 mm wide bays. Cut two 4.5 mm screw holes in the back plate 18 mm from each end and 12 mm from the top edge, and cut a 14 mm wide, 8 mm deep finger notch in the front edge of the shelf below each bay. Keep plate, shelf, divider, and bay dimensions parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Back plate 200 × 60 × 6 mm; shelf 200 × 35 × 6 mm; 7 dividers 3 mm thick × 20 mm tall × 28 mm deep at 25 mm centres (6 bays, 22 mm clear); screw holes 2 × Ø 4.5 mm, 18 mm from ends, 12 mm from top; 6 finger notches 14 mm wide × 8 mm deep.
- **CSG ops needed:** `union` (back plate, shelf, dividers), `difference` (screw holes, finger notches, optional inner-corner relief).

### 27. Two-tier test-tube rack

```text
Model a two-tier test-tube rack: an 88 x 128 x 70 mm frame with a 6 mm thick top plate and a 6 mm thick bottom plate joined by four 10 x 10 mm corner posts. In the top plate cut a 4 x 6 grid of 16.5 mm through-holes on 20 mm centres, and in the top face of the bottom plate cut matching 14.5 mm diameter, 4 mm deep locating pockets on the same grid. Chamfer the top outer edges of the top plate with 3 mm angled cuts. Generate the holes and pockets by repeating rows and columns, keep plate thickness, post size, hole diameter, and pitch parametric, and report the hole count, watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Frame 88 × 128 × 70 mm; plates 6 mm thick; posts 4 × (10 × 10 mm); hole grid 4 rows × 6 columns = 24 holes Ø 16.5 mm on 20 mm centres; bottom locating pockets Ø 14.5 × 4 mm deep; top edge chamfers 3 mm.
- **CSG ops needed:** `union` (top plate, bottom plate, posts), `difference` (24 through-holes, 24 locating pockets, chamfer cuts).

### 28. Wall-mounted filament spool holder

```text
Model a wall-mounted spool holder for 1 kg filament spools: a 70 x 90 x 6 mm wall plate with two 5.5 mm screw holes on the vertical centre line, 60 mm apart, a 30 mm diameter, 110 mm long horizontal spindle projecting from the plate 20 mm below its top edge, and two 4 mm thick triangular gussets with 30 mm legs joining the underside of the spindle to the plate. Add a 34 mm diameter, 6 mm tall retaining lip at the spindle tip. The spool rides directly on the spindle, so no bearing is needed. Keep the spindle diameter, length, plate size, and gusset size parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Wall plate 70 × 90 × 6 mm; 2 × Ø 5.5 mm holes, 60 mm apart on the vertical centre line; spindle Ø 30 × 110 mm; retaining lip Ø 34 × 6 mm; gussets 2 × (4 mm thick, 30 mm legs).
- **CSG ops needed:** `union` (wall plate, spindle, gussets, retaining lip), `difference` (screw holes, optional spindle tip chamfer), `intersection` optional (trim gussets to triangles).

---

## E. Gears & mechanical parts from primitives

millmesh 0.1.0 has no dedicated gear primitive, and that is the point of these prompts: each gear is built from ordinary primitives (a root cylinder plus rotated tooth boxes, or a revolved blank) and then cut with bores, keyways, and lightening holes. The tooth shapes are simplified rather than true involute profiles, which is fine for visual models, low-speed printed mechanisms, and learning the workflow; for precise power transmission, generate the tooth profile externally and use millmesh for the blank, bore, and mounting features.

### 29. Spur gear, module 2, 24 teeth

```text
Build a spur gear from primitives, not from a gear generator: module 2, 24 teeth, 10 mm face width. Start with a root cylinder 43 mm in diameter (pitch diameter 48 mm, outside diameter 52 mm, root diameter 43 mm). Union 24 identical tooth blocks, each 3.2 mm wide and 4.5 mm tall, rotated about the Z axis in 15-degree steps and sitting on the root cylinder so the tips reach 52 mm. Add a 24 mm diameter, 12 mm long hub centred on the gear. Cut a 12 mm bore through everything, a 4 mm wide, 2 mm deep keyway at the top of the bore, and six 6 mm lightening holes on a 32 mm bolt circle. Keep tooth count, module, face width, bore, and keyway parametric, check watertightness, and report volume and bounding box.
```

- **Suggested dimensions:** Module 2; 24 teeth; pitch Ø 48 mm; tip Ø 52 mm; root Ø 43 mm; face width 10 mm; teeth 3.2 × 4.5 mm × 24 at 15° steps; hub Ø 24 × 12 mm; bore Ø 12 mm; keyway 4 × 2 mm; lightening holes 6 × Ø 6 mm on a 32 mm bolt circle.
- **CSG ops needed:** `union` (root cylinder, 24 tooth blocks, hub), `difference` (bore, keyway, lightening holes), `intersection` optional (taper or trim teeth with a cone or angled cutter).

### 30. GT2 timing-belt pulley, 20 teeth

```text
Build a GT2 timing-belt pulley from primitives: 20 teeth on a 2 mm pitch (pitch diameter about 12.7 mm), 7 mm belt width. Start with a 10.8 mm root cylinder 7 mm tall, union 20 tooth ribs 1.3 mm wide and 0.7 mm tall rotated in 18-degree steps so the outside diameter is about 12.2 mm, and add 16 mm diameter, 1.5 mm thick flanges at both ends of the belt groove plus a 10 mm diameter, 14 mm long hub. Cut a 5.2 mm bore through the whole part for a 5 mm shaft, and a 2.6 mm radial pilot hole for an M3 set screw through the hub into the bore. Keep tooth count, pitch, bore, and widths parametric, report watertightness, and report volume and bounding box.
```

- **Suggested dimensions:** 20 teeth; 2 mm pitch; pitch Ø 12.73 mm; root Ø 10.8 mm; tooth ribs 1.3 × 0.7 mm at 18° steps; belt width 7 mm; flanges 2 × Ø 16 × 1.5 mm; hub Ø 10 × 14 mm; bore Ø 5.2 mm; set-screw pilot Ø 2.6 mm.
- **CSG ops needed:** `union` (root cylinder, teeth, flanges, hub), `difference` (bore, set-screw pilot hole).

### 31. Ratchet wheel and pawl

```text
Model a ratchet wheel and a matching pawl from primitives. The wheel starts as a 44 mm diameter, 8 mm thick cylinder: cut 16 asymmetric notches around the rim, each 4 mm deep, with one vertical leading face and one 30-degree ramp, spaced every 22.5 degrees so the teeth keep the full 44 mm diameter at their tips and 36 mm at their roots. Cut a 10 mm bore and a 3 mm wide, 1.5 mm deep keyway. The pawl is a 30 mm long, 8 mm wide, 6 mm thick lever with a 3.4 mm pivot hole 6 mm from one end and a 30-degree wedge nose at the other end shaped to match the notches. Keep tooth count, diameters, and angles parametric, report watertightness for both parts, and give volume and bounding box for each.
```

- **Suggested dimensions:** Wheel blank Ø 44 × 8 mm; 16 notches, 4 mm deep, 30° ramp, 22.5° pitch; bore Ø 10 mm; keyway 3 × 1.5 mm; pawl 30 × 8 × 6 mm; pivot hole Ø 3.4 mm, 6 mm from end; nose wedge 30°.
- **CSG ops needed:** `union` (wheel body, optional hub; pawl body and nose), `difference` (rim notches cut with rotated wedge or box cutters, bore, keyway, pivot hole), `intersection` (shape the pawl nose from a wedge).

### 32. Planetary gear set: sun, planet, and ring gear solids

```text
Lay out the gear solids of a simple planetary set from primitives and CSG, module 1.5, face width 5.5 mm: a 12-tooth sun, one 18-tooth planet, and a 48-tooth internal ring gear. Build the sun from a 14.25 mm root cylinder plus 12 tooth blocks 2.3 mm wide and 3.4 mm tall (tip diameter 21 mm), with a 6 mm bore and a 12 mm diameter, 9 mm long hub. Build the planet the same way from a 23.25 mm root cylinder plus 18 tooth blocks (tip diameter 30 mm) and a 6 mm bore. Build the ring from an 85 mm outside diameter, 5.5 mm tall cylinder with 48 internal tooth pockets cut from the inside, leaving tips at 70.5 mm diameter and roots at 75.75 mm diameter. Model the three gears as separate solids, not assembled, because meshing teeth overlap by design; the sun-to-planet centre distance is 22.5 mm if you want to lay out three planets at 120 degrees. Keep tooth counts and module parametric, check each part is watertight, and report volume and bounding box for the sun, the planet, and the ring.
```

- **Suggested dimensions:** Module 1.5; face width 5.5 mm; sun 12T: tip Ø 21 mm, root Ø 14.25 mm, bore Ø 6 mm, hub Ø 12 × 9 mm; planet 18T: tip Ø 30 mm, root Ø 23.25 mm, bore Ø 6 mm; ring 48T: OD 85 mm, internal tip Ø 70.5 mm, root Ø 75.75 mm; tooth blocks 2.3 × 3.4 mm; sun–planet centre distance 22.5 mm; (sun + ring) / 3 = 20 planets for even spacing.
- **CSG ops needed:** `union` (root cylinders, tooth blocks, sun hub), `difference` (bores, 48 internal tooth pockets in the ring), `intersection` optional (trim teeth to a tip cylinder).

### 33. Gear rack for the module-2 gear

```text
Model a straight gear rack that mates with a module-2, 24-tooth spur gear: a 160 x 16 x 12 mm rectangular bar with 24 teeth along its top edge, each tooth 3.2 mm wide and 4.5 mm tall, spaced at the module-2 circular pitch of 6.283 mm. Cut two 4.5 mm M4 mounting holes 10 mm from each end, centred on the bar, and chamfer both ends of the top edge with 2 mm angled cuts. Keep the tooth pitch derived from a module parameter, keep bar length and hole positions parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Bar 160 × 16 × 12 mm; 24 teeth 3.2 mm wide × 4.5 mm tall at 6.283 mm pitch; 2 × Ø 4.5 mm holes 10 mm from the ends; 2 mm lead-in chamfers at the rack ends.
- **CSG ops needed:** `union` (bar, 24 tooth blocks), `difference` (mounting holes, chamfer cuts).

### 34. Knurled control knob with D-shaft bore

```text
Model a knurled control knob from primitives: a 30 mm diameter, 20 mm tall cylinder with 24 straight knurl ridges, each a 2 mm wide, 1.2 mm tall box unioned around the outside in 15-degree steps, and a 26 mm diameter, 1.5 mm deep recess in the top face. Cut a D-shaped shaft bore: a 6.2 mm diameter bore with a flat 5.0 mm from the centre to suit a 6 mm D-shaft (test-fit an actual shaft before committing), a 2.6 mm radial pilot hole for an M3 set screw from the side into the bore, and a 30-degree V-notch 1 mm deep and 3 mm long cut into the top rim as a pointer. Keep knurl count, knob size, and bore geometry parametric, report watertightness, and report volume and bounding box.
```

- **Suggested dimensions:** Body Ø 30 × 20 mm; 24 knurls 2 × 1.2 mm at 15° steps; top recess Ø 26 × 1.5 mm deep; D-bore Ø 6.2 mm with flat 5.0 mm from centre; set-screw pilot Ø 2.6 mm; pointer notch 1 mm deep × 3 mm long at 30°.
- **CSG ops needed:** `union` (body, knurl ridges), `difference` (top recess, D-bore, flat cut, set-screw pilot, pointer notch).

---

## F. Cutouts, hole arrays & print-ready parts

These prompts are about repetition, patterns, and calibration. Describe the array by its rule (rows, columns, pitch, offset) so the agent builds it with a loop or repeated construction rather than a wall of hand-typed coordinates.

### 35. Mounting plate with a parametric M3 hole grid

```text
Model a 100 x 80 x 5 mm mounting plate with a 5 x 4 grid of 3.4 mm M3 clearance holes on 15 mm centres, centred on the plate, each with a 6.0 mm diameter, 2.5 mm deep counterbore on the top face. Add four 4.5 mm M4 mounting holes 10 mm in from each corner, and chamfer all four plate corners with 6 mm x 45-degree cuts. Expose rows, columns, pitch, hole diameter, counterbore size, and plate dimensions as parameters; generate the hole and counterbore arrays by repetition, not by typing out each hole. Report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Plate 100 × 80 × 5 mm; 5 × 4 grid of Ø 3.4 mm through-holes on 15 mm pitch, Ø 6.0 × 2.5 mm counterbores; 4 × Ø 4.5 mm corner holes inset 10 mm; 6 mm corner chamfers.
- **CSG ops needed:** `difference` (hole array, counterbore array, corner mounting holes, chamfer cuts); `intersection` optional (build the plate from a chamfered octagonal outline via `extrude`).

### 36. Hex-pattern ventilation grille panel

```text
Model a 120 x 80 x 2 mm ventilation grille panel with a staggered pattern of 4 mm holes: rows every 6 mm, holes within each row spaced 8 mm apart, and every other row offset by 4 mm. Keep a solid 8 mm border around the panel with no holes: skip any hole whose centre falls within 8 mm of an edge. Add four 3.4 mm mounting holes at the corners, centres 5 mm in from each edge. Expose panel size, hole diameter, row pitch, column pitch, and border as parameters, generate the pattern by repeating rows and columns, and report the final hole count, watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Panel 120 × 80 × 2 mm; hex-staggered holes Ø 4 mm; row pitch 6 mm; column pitch 8 mm; alternate rows offset 4 mm; border 8 mm solid; corner holes 4 × Ø 3.4 mm inset 5 mm.
- **CSG ops needed:** `difference` (staggered hole array, corner mounting holes).

### 37. Cable pass-through plate with grommet slots

```text
Model a cable pass-through plate for a desk modesty panel: a 160 x 60 x 3 mm plate with six rounded-end slots, each 25 mm long and 12 mm wide, in a single row on 22 mm centres, centred on the plate. Build each slot cutter as two 12 mm diameter cylinders joined by a 12 x 13 mm box so the ends are semicircular, and subtract six copies. Cut two 4.5 mm M4 mounting holes 10 mm from each end on the centre line. Keep plate size, slot length, slot width, pitch, and count parametric, generate the slot array by repetition, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Plate 160 × 60 × 3 mm; 6 stadium slots 25 × 12 mm on 22 mm centres; slot cutter = 2 × Ø 12 mm cylinders + 12 × 13 mm box; 2 × Ø 4.5 mm mounting holes 10 mm from each end.
- **CSG ops needed:** `union` (cylinders and box that build each slot cutter), `difference` (six slot cutters, mounting holes).

### 38. FDM tolerance test coupon

```text
Model an FDM tolerance test coupon on a 120 x 70 x 6 mm base plate. On the left side, cut a row of five through-holes of 3.0, 3.2, 3.4, 3.6, and 3.8 mm diameter on 12 mm centres, a second row of four through-holes of 4.0, 4.2, 4.4, and 4.6 mm on 12 mm centres, and a third row of three pins 15 mm tall and 4.8, 5.0, and 5.2 mm in diameter on 10 mm centres. On the right side, cut two bearing test holes 22.0 and 22.3 mm in diameter on 27 mm centres for a 608 bearing press-fit and slip-fit check, and two holes of 5.5 and 5.7 mm for checking M4 heat-set insert fit. On the back edge, add a snap-test cantilever 30 mm tall, 10 mm wide, and 1.2 mm thick rising vertically from the plate, with a 0.6 mm barb near its free end and free space on both sides so it can flex. Keep at least 3 mm of material between any two features, lay out the groups without overlap, keep all sizes parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base 120 × 70 × 6 mm; hole row A: Ø 3.0, 3.2, 3.4, 3.6, 3.8 mm at 12 mm pitch; row B: Ø 4.0, 4.2, 4.4, 4.6 mm at 12 mm pitch; pins: 3 × Ø 4.8, 5.0, 5.2 mm × 15 mm tall at 10 mm pitch; bearing holes Ø 22.0 and 22.3 mm at 27 mm centres; M4 insert test holes Ø 5.5 and 5.7 mm; snap-test cantilever 30 mm tall × 10 mm wide × 1.2 mm thick with a 0.6 mm barb (it rises from the back edge and makes the overall height 36 mm); minimum 3 mm web between features.
- **CSG ops needed:** `union` (base plate, three pins, snap clip), `difference` (all through-holes, barb and lead-in shaping cuts), `intersection` optional (shape the barb from a wedge).

### 39. Lightening-hole stiffened bracket

```text
Model a weight-reduced mounting bracket: an 80 x 50 x 4 mm base plate, a 50 x 40 x 4 mm upright plate rising at 90 degrees along the back edge, and two 3 mm thick triangular ribs with 25 mm legs joining the plates 15 mm in from each side. Cut three triangular lightening holes 14 mm on each side in the base plate and two 12 mm circular lightening holes in the upright, keeping at least 6 mm of material around every hole and rib. Cut two 5.5 mm mounting holes at the front corners of the base and two 3.4 mm holes in the upright. Keep all plate sizes, rib sizes, and hole sizes parametric, and report watertightness, volume, and bounding box.
```

- **Suggested dimensions:** Base 80 × 50 × 4 mm; upright 50 × 40 × 4 mm; ribs 2 × (3 mm thick, 25 mm legs) at 15 mm from the sides; base lightening holes 3 × (14 mm triangle cutouts); upright lightening holes 2 × Ø 12 mm; base mounting holes 2 × Ø 5.5 mm; upright holes 2 × Ø 3.4 mm; minimum 6 mm around holes and ribs.
- **CSG ops needed:** `union` (base plate, upright plate, ribs), `difference` (triangular and circular lightening holes, mounting holes), `intersection` optional (trim ribs to right-triangle prisms).

### 40. Snap-fit cable clips in four sizes

```text
Model a family of four snap-fit cable clips for 3, 4, 6, and 8 mm cables from one parameterised definition. Each clip is a 10 mm wide C-shaped clamp: the inner diameter is the cable diameter plus 0.4 mm, the radial wall is 2.4 mm, and the opening is 25 percent narrower than the cable diameter, with 45-degree lead-in chamfers on both opening edges. Add a 20 mm long, 10 mm wide, 4 mm thick mounting tab extending from the bottom of the ring with a 3.4 mm M3 hole 6 mm from its far end. Build each clamp as an outer cylinder minus the cable bore, subtract the opening slot from one side, union the tab, then cut the lead-in chamfers and the mounting hole. Keep cable diameter as the driving parameter, and for each of the four clips report the outer diameter, volume, watertightness, and bounding box.
```

- **Suggested dimensions:** Cable Ø 3, 4, 6, 8 mm; clamp ID = cable + 0.4 mm (3.4, 4.4, 6.4, 8.4 mm); radial wall 2.4 mm (OD 8.2, 9.2, 11.2, 13.2 mm); opening 25% narrower than cable (2.25, 3.0, 4.5, 6.0 mm) with 45° lead-in chamfers; clamp width 10 mm; tab 20 × 10 × 4 mm with Ø 3.4 mm hole 6 mm from the end.
- **CSG ops needed:** `union` (clamp ring, mounting tab), `difference` (cable bore, opening slot, lead-in chamfer cuts, mounting hole); `revolve` optional for the ring blank.

---

## Writing your own prompt

The 40 briefs follow one pattern; reuse it for your own parts:

1. **Say what the part is for and its envelope**, in millimetres: "a wall bracket for X, fitting within A x B x C mm".
2. **Describe the solid in CSG order:** the big shapes to `union`, then every pocket, window, slot, and hole to `difference`, then any trim to `intersection`.
3. **Give real-world mating dimensions**, not guesses: PCB size, motor pattern, bearing number, hose diameter, screw size. State the expected fit ("slip", "press", "snug") and the clearance per side.
4. **Name what should be parametric:** "keep wall thickness, hole diameter, pitch, and clearance as parameters".
5. **Close with verification:** "check that the result is watertight, and report volume, surface area, triangle count, and bounding box before exporting STL." Treat `watertight: false` as a failure to fix, not a warning to ignore.

Three habits keep an agent out of trouble with millmesh's BSP kernel: let cutters overshoot walls by 0.5–1 mm instead of ending flush, keep features and gaps well above the `1e-6` model tolerance, and avoid placing a cut exactly tangent to a curved face (offset it slightly instead). If a boolean misbehaves, simplify the operand order or split one complicated cut into two simpler ones.

---

## See also

- [print-tolerances.md](print-tolerances.md) — where the clearance, insert, and shrinkage numbers come from, and how to calibrate them.
- [glossary.md](glossary.md) — primitives, booleans, watertightness, tessellation, and other terms used above.
- [../docs/FAQ.md](../docs/FAQ.md) — millmesh's precision, robustness, and workflow details.
- [../examples/](../examples/) — runnable `.mm` scenes once you want to see the syntax.

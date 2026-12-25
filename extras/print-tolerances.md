# Print Tolerances & Fit Guide

Practical starting numbers for designing parts that fit on real FDM and SLA printers: clearances, press fits, snap fits, heat-set inserts, hole compensation, shrinkage, and minimum feature sizes.

> **Read this first: your machine is the authority.**
> Every number in this guide is a starting point, not a guarantee. Printer calibration, nozzle diameter, layer height, wall count, extrusion multiplier, cooling, print orientation, filament brand and moisture, resin formulation, post-curing, and even the size of the part all move the result by more than the differences between the columns below. Two printers with the same model and the same G-code can disagree by 0.1–0.2 mm on the same hole. **Print a calibration coupon on your printer with your material before committing to a design with tight fits**, then adjust using the workflow in [section 8](#8-calibration-workflow). When a number here disagrees with your caliper, believe the caliper.

All dimensions are in millimetres (the same unit millmesh uses by convention).

---

## 1. How to read the numbers

**Per side versus diametral.** For round fits, a clearance can be quoted two ways, and mixing them up is the most common tolerance mistake:

- **Per-side (radial) clearance** is the gap on one side between hole and shaft.
- **Diametral clearance** is the total gap across the diameter: twice the per-side value.

So a 6 mm shaft with 0.25 mm clearance *per side* needs a **6.5 mm hole** (`6 + 2 × 0.25`), not a 6.25 mm hole. This guide gives per-side numbers in the main column and the diametral equivalent next to it. For press fits the clearance is negative: a per-side *interference* of 0.10 mm means the hole is 0.20 mm smaller in diameter than the shaft.

**Worked examples (FDM, PLA/PETG, 0.4 mm nozzle):**

| Mating parts | Fit | Arithmetic | Model the hole at |
| --- | --- | --- | --- |
| 6 mm shaft in a printed bore | Slip fit, 0.25 per side | 6 + 2 × 0.25 | Ø 6.5 mm |
| 8 mm dowel pin in a printed boss | Press fit, 0.10 per side interference | 8 − 2 × 0.10 | Ø 7.8 mm |
| 608 bearing (22 mm OD) in a housing | Press fit, 0.10–0.15 per side interference | 22 − (0.2 to 0.3) | Ø 21.7–21.8 mm, tested first |
| M3 screw through a clearance hole | Free clearance | 3.0 + 2 × 0.2 | Ø 3.4 mm |

**Holes print tight more often than they print loose.** On FDM, holes typically come out 0.1–0.3 mm *undersized* relative to the model because the extruded perimeter bulges inward into the hole arc. The fit tables below already assume a typical calibrated printer for the *clearance* side, but the *absolute* hole size still drifts with your profile. That is why the coupon matters, and why you should not stack a CAD allowance, a slicer hole compensation, and a clearance table all on top of each other without measuring in between.

---

## 2. Fit classes: FDM and SLA at a glance

Assumptions for the table: a calibrated FDM printer with a 0.4 mm nozzle and 0.1–0.2 mm layers in PLA or PETG; a calibrated MSLA printer at 0.05 mm layers in standard or tough resin; hole and shaft sizes roughly 3–40 mm, engagement under about 30 mm, hole axis printed vertically where possible; both parts printed in the same material on the same machine. **Values are per side; diametral = 2 × per side.**

| Fit class | What it feels like | FDM per side | FDM on diameter | SLA per side | SLA on diameter |
| --- | --- | --- | --- | --- | --- |
| **Free / loose** | Drops together, visible play; good for lids, hinges, sliding drawers printed together | 0.30–0.50 | 0.60–1.00 | 0.15–0.20 | 0.30–0.40 |
| **Slip fit** | Slides by hand with a little wobble; removable pins, axles, lids, alignment features | 0.20–0.30 | 0.40–0.60 | 0.10–0.15 | 0.20–0.30 |
| **Close sliding** | Guided motion, minimal play; pivots, plungers, telescoping tubes | 0.12–0.20 | 0.24–0.40 | 0.05–0.10 | 0.10–0.20 |
| **Transition / locating** | Snug, taps in with light hand pressure; stays put, can be separated with effort | 0.05–0.10 | 0.10–0.20 | 0.02–0.05 | 0.04–0.10 |
| **Press fit (interference)** | Requires a vice, clamps, or firm taps; retaining pins, bearings, inserts | −0.05 to −0.15 | −0.10 to −0.30 | −0.05 to −0.10 | −0.10 to −0.20 |

Notes that matter more than the table:

- **Small holes bind.** Below about Ø 3 mm, FDM holes tend to print undersized and slightly faceted. Add 0.05–0.10 mm extra clearance per side for small holes, or drill/ream after printing when the fit is critical.
- **Long engagements bind.** A 40 mm deep bore has far more chance to go out of round than a 6 mm one. Add 0.05–0.10 mm per side for engagement over ~30 mm, or relieve the bore so only 5–10 mm does the locating.
- **Horizontal holes sag.** A hole printed with its axis horizontal comes out slightly oval, with 0.1–0.3 mm of sag at the top. For close fits, print the hole axis vertical, design a teardrop hole, or add 0.1–0.2 mm clearance and expect a looser fit.
- **Printed-to-printed versus printed-to-metal.** The table is for two printed parts (or a printed part and a commodity metal pin). Ground metal parts are more consistent, so the interference can be at the tighter end of the range; brittle resins and PLA may crack before a metal pin seats.
- **PLA creeps.** A press fit in PLA can loosen over weeks under sustained load, especially in a warm enclosure. PETG or ABS/ASA hold clamping force better; add a mechanical retainer (screw, clip, cross-pin) for anything safety- or load-bearing.
- **SLA resin is brittle until it is not.** Standard resin handles slip fits and light press fits well because it is dimensionally consistent, but thin snap features snap off. Use a tough or ABS-like resin for anything that flexes.

---

## 3. Material and process adjustments

Use the table above as the PLA/PETG FDM baseline and the tough-resin SLA baseline, then adjust as follows.

| Material / process | Change to clearance vs baseline | Press-fit interference (per side) | Notes |
| --- | --- | --- | --- |
| **PLA (FDM)** | Baseline | 0.05–0.10 mm | Stiff and dimensionally stable when cool; brittle under shock; softens around 55–60 °C. Good for slip fits; use PETG for flexing snaps. |
| **PETG (FDM)** | +0.05 mm per side | 0.10–0.15 mm | More ductile, better for press fits, clips, and snap fits. Slightly more ooze and stringing; parts can fuse if printed too hot and too close. |
| **ABS / ASA (FDM)** | +0.05–0.10 mm per side | 0.10–0.15 mm | Shrinks and warps more; an enclosure helps. Acetone vapor smoothing changes holes and walls by roughly 0.05–0.15 mm. |
| **TPU (FDM)** | +0.10–0.20 mm per side | 0.15–0.30 mm | Flexible; tolerance depends on shore hardness (95A vs 85A). A TPU sleeve can be an intentional press-fit or friction grip. |
| **Nylon / PA (FDM)** | +0.05–0.10 mm per side | 0.10–0.15 mm | Shrinks noticeably and absorbs moisture, swelling after printing. Dry the filament, print from a dry box, and measure after a day of conditioning. |
| **PC / PC-blend (FDM)** | +0.05 mm per side | 0.10–0.15 mm | Tough and heat resistant; needs high nozzle and bed temperatures and good cooling control. |
| **Standard SLA resin (405 nm)** | Use SLA column | 0.05–0.10 mm | Very consistent dimensions but brittle; avoid thin snap arms and heavy interference. Over-curing makes it more brittle. |
| **Tough / ABS-like SLA resin** | Use SLA column, +0.02 mm on sliding fits | 0.05–0.10 mm | Better elongation for snap fits and press fits; follow the resin's exposure and post-cure profile. |
| **SLS / MJF nylon (outside this guide's scope)** | Typically +0.30–0.50 mm per side | 0.10–0.15 mm | As-printed holes run small and powdery; bead blasting opens holes slightly. |

**Post-processing shifts everything.** Acetone smoothing (ABS/ASA), resin washing and post-curing, sanding, and vapor smoothing all move surfaces by 0.05–0.2 mm. If you plan to post-process, size the fit after a post-processed coupon, not a raw print.

---

## 4. Metal parts in printed holes

Metal pins, bearings, and magnets are dimensionally trustworthy, so the uncertainty is entirely in the printed hole. Model in a small allowance, print a test boss, and measure with calipers before printing the whole part.

| Metal part | Nominal size | FDM press-fit hole Ø | FDM slip-fit hole Ø | SLA tough press-fit hole Ø | Notes |
| --- | --- | --- | --- | --- | --- |
| Steel dowel pin | 3 mm | 2.85–2.90 | 3.20–3.30 | 2.90–2.95 | Add 0.05 mm more interference if the pin still falls out after cooling. |
| Steel dowel pin | 4 mm | 3.80–3.90 | 4.20–4.30 | 3.90–3.95 | Print hole axis vertical; use at least 4 perimeters. |
| Steel dowel pin | 5 mm | 4.80–4.90 | 5.20–5.30 | 4.90–4.95 | |
| Steel dowel pin / shaft | 8 mm | 7.70–7.80 | 8.20–8.30 | 7.80–7.90 | For an 8 mm smooth rod that must slide, aim for the slip-fit range. |
| Neodymium magnet | 6 × 3 mm disc | 5.80–5.90 | — | 5.90–5.95 | Press fit; stop short of the surface with a 0.2 mm cap layer or glue. |
| Ball bearing 624 | 13 mm OD | 12.70–12.80 | 13.20–13.30 | 12.80–12.90 | Measure the actual bearing; tolerances vary slightly by brand. |
| Ball bearing 625 | 16 mm OD | 15.70–15.80 | 16.20–16.30 | 15.80–15.90 | |
| Ball bearing 608 | 22 mm OD | 21.70–21.80 | 22.20–22.30 | 21.80–21.90 | The classic skateboard bearing; print the housing with ≥ 4 perimeters and ≥ 6 mm wall around it. |
| Ball bearing 6001 | 28 mm OD | 27.70–27.80 | 28.20–28.30 | 27.80–27.90 | |

**Why the bearing numbers look tighter than the pin numbers:** a bearing's outer ring is thin and hard. Too much interference distorts the race and the bearing binds; too little and the outer ring spins in the housing. For bearings, err toward less interference, test the housing, and add a retaining shoulder or a dab of retaining compound if the fit is loose. Bearing dimensions follow manufacturer tables (for example SKF's published bore, OD, and width data); the housing fit is then tuned to your printer.

**Always print a hole test before the real part.** A 20 × 20 × 8 mm coupon with a 3 mm, 4 mm, 5 mm, 8 mm, and 22 mm hole takes ten minutes and saves a whole reprint.

---

## 5. Fasteners: inserts, screws, and holes

### 5.1 Heat-set inserts (M3, M4, M5)

Heat-set inserts are threaded brass (or stainless) bushings with a knurled outside that is melted into a printed hole with a soldering iron. **The hole is sized to the insert, not to the screw.** The values below match common knurled inserts sold for 3D printing; always check your insert vendor's datasheet, because short/long versions and different brands use different hole diameters.

| Thread | Insert hole Ø (FDM starting point) | Minimum hole depth | Boss outer Ø (recommended) | Boss wall around insert | Typical insert length |
| --- | --- | --- | --- | --- | --- |
| **M3** | 4.0 mm (4.0–4.2) | Insert length + 1–2 mm (≈ 7–8 mm for a 5.7 mm insert) | 7.0 mm (6.5–7.5) | ≥ 1.4–1.5 mm | 4–6 mm (5.7 mm common) |
| **M4** | 5.6 mm (5.5–5.8) | Insert length + 1–2 mm (≈ 9–10 mm for an 8 mm insert) | 9.0 mm (8.5–9.5) | ≥ 1.6–1.7 mm | 6–8 mm |
| **M5** | 6.4–6.6 mm | Insert length + 1–2 mm (≈ 11–12 mm for a 10 mm insert) | 11.0 mm (10.5–12.0) | ≥ 2.0–2.3 mm | 8–10 mm |

Practice notes:

- **Hole diameter is critical.** Too small and the insert will not start or will crack the boss; too large and the insert spins or pulls out. If in doubt, start 0.1 mm small on your coupon and open it with a drill bit.
- **Depth and boss height.** Make the hole at least 1 mm deeper than the insert (2 mm is better) so displaced plastic has somewhere to go and the insert cannot bottom out. The boss should be at least insert length + 1–2 mm tall and sit on the base plate or a wall, not float in mid-air.
- **Perimeters beat infill.** A boss with 4 or more perimeters and good layer bonding holds an insert far better than a thin wall around sparse infill. Add 2–3 ribs from the boss to the nearest wall or base for anything that sees torque.
- **Straight bore.** A plain vertical cylinder is the right hole; no taper, no thread modeled into the plastic. A 0.2–0.3 mm chamfer at the rim helps the insert start straight, or install it with a flat tip and light pressure.
- **Temperature.** Start at the low end of your filament's print range plus a little (roughly 200–220 °C for PLA, 230–250 °C for PETG) and practice on a scrap boss. Too hot melts the surrounding wall and deforms the part; too cold tears the plastic and pushes the insert crooked.
- **Test pull-out on a scrap boss.** Strength depends mostly on boss wall thickness, perimeters, and layer adhesion, not on the brand of the insert.
- **SLA:** Heat-set inserts work in SLA resin only with care; many resins soften, crack, or craze under a hot iron. For resin parts, prefer a captured hex nut pocket, a self-tapping screw, or a glued-in threaded insert. If you do heat-set resin, test on a scrap piece first.

### 5.2 Self-tapping (thread-forming) screws into plastic

For low-cost, low-cycle joints, a thread-forming screw cuts or forms its own thread in a printed pilot hole.

| Screw | Pilot hole Ø (FDM) | Boss outer Ø | Typical use |
| --- | --- | --- | --- |
| M2 | 1.6–1.7 mm | 4.5–5.0 mm | Small electronics, light covers |
| M3 | 2.5–2.7 mm | 6.0–7.0 mm | Enclosure lids, light brackets |
| M4 | 3.3–3.6 mm | 8.0–9.0 mm | Heavier brackets, mounts |
| M5 | 4.2–4.5 mm | 10.0–11.0 mm | Load-bearing joints that are seldom opened |

- Use **thread-forming** screws designed for plastics (for example PT/K-style or plastic-specific pan-head screws), not machine screws meant for a tapped nut. Machine screws need a nut trap or a heat-set insert.
- Direct screws are good for **1–3 assembly cycles**. Every re-insertion strips a little plastic; for anything serviceable, use heat-set inserts.
- Add a small chamfer or countersink (about 1 mm deep) at the pilot hole so the screw starts straight, and keep the boss wall at least as thick as the values above.

### 5.3 Nut traps and clearance holes

**Hex nut traps** (pocket sized so a standard hex nut presses in and cannot rotate):

| Nut | Across flats (nominal) | Printed trap across flats (FDM) | Trap depth (FDM) |
| --- | --- | --- | --- |
| M3 | 5.5 mm | 5.7–5.8 mm | Nut thickness + 0.2–0.3 mm |
| M4 | 7.0 mm | 7.2–7.3 mm | Nut thickness + 0.2–0.3 mm |
| M5 | 8.0 mm | 8.2–8.3 mm | Nut thickness + 0.2–0.3 mm |

For SLA, add 0.10–0.15 mm instead of 0.2–0.3 mm to the across-flats size. A pocket slightly too small is better than one too large: you can always press the nut in with a vice or a soldering iron, but a spinning nut is useless. Leave a 0.5–1.0 mm lip or a thin sacrificial bridge if the nut sits in a blind pocket and must not fall out before the screw engages.

**Screw clearance holes** (screw passes through freely; the nut or insert does the holding):

| Screw | Typical machine clearance hole (engineering tables) | Model at (FDM) | Model at (SLA) |
| --- | --- | --- | --- |
| M3 | 3.2–3.4 mm | 3.3–3.4 mm | 3.2–3.3 mm |
| M4 | 4.3–4.5 mm | 4.5–4.6 mm | 4.35–4.5 mm |
| M5 | 5.3–5.5 mm | 5.5–5.6 mm | 5.4–5.5 mm |

These FDM starting points already account for typical hole shrink of 0.1–0.2 mm: a modeled Ø 3.4 mm hole often measures 3.2–3.3 mm and passes an M3 screw cleanly. **Measure your coupon before adding more**, or you will end up with holes that are loose in a different way. Typical machine clearance ranges follow standard fastener tables such as those in *Machinery's Handbook*.

**Counterbores for socket-head cap screws** (head diameter + 0.3–0.5 mm clearance, so the head sits below the surface):

| Screw | Socket cap head Ø (nominal) | Counterbore Ø (FDM) | Counterbore depth |
| --- | --- | --- | --- |
| M3 | 5.5 mm | 5.9–6.1 mm | Head height + 0.2–0.3 mm (≈ 3.2–3.3 mm) |
| M4 | 7.0 mm | 7.4–7.6 mm | Head height + 0.2–0.3 mm (≈ 4.2–4.3 mm) |
| M5 | 8.5 mm | 8.9–9.1 mm | Head height + 0.2–0.3 mm (≈ 5.2–5.3 mm) |

---

## 6. Snap fits

A snap fit is a cantilever beam that bends during assembly and clicks back behind an undercut. Three things decide whether it works: enough **undercut** to hold, enough **lead-in** to deflect the beam, and low enough **strain** that the beam (or the layer bond at its root) does not crack.

**Undercut (engagement) per side:**

| Snap duty | FDM undercut per side | SLA tough resin undercut per side |
| --- | --- | --- |
| Light, reusable (opens many times) | 0.3–0.5 mm | 0.15–0.25 mm |
| Standard latch (occasional opening) | 0.5–0.8 mm | 0.3–0.4 mm |
| Heavy or near-permanent | 0.8–1.0 mm | 0.4–0.6 mm |

**Geometry rules of thumb:**

- **Lead-in chamfer:** 30–45° over 0.5–1.0 mm on FDM (0.3–0.5 mm on SLA) so the mating part pushes the beam aside instead of shearing it off.
- **Beam thickness `t`:** 1.0–2.0 mm on FDM (at least 2–3 perimeters), 0.8–1.5 mm on SLA tough resin. Thinner bends easier; thicker holds harder and cracks sooner.
- **Beam length `L`:** at least 5× the undercut, ideally 8–10× for anything reused. A long, thin beam is far more durable than a short, thick one.
- **Deflection room:** leave a 0.2–0.3 mm gap on the far side of the latch so the beam can actually move without bottoming out against a wall, and keep the beam's root free of sharp inside corners (a 0.5–1.0 mm fillet at the root helps; millmesh has no filleting operation, so build the root with a small wedge, thicken it locally, or accept the sharp corner and reduce the strain limit).
- **Print orientation:** FDM parts are weakest between layers. If the bending stress pulls layers apart, the beam can delaminate before the material's strain limit is reached.

**Strain check.** For a cantilever of thickness `t` (in the bending direction), effective length `L`, and tip deflection `δ`, the approximate maximum strain at the root is:

```
ε ≈ 1.5 · t · δ / L²
```

Keep `ε` below the allowable strain for the material. Rearranged, the minimum beam length for a given undercut `δ = undercut` is `L ≥ sqrt(1.5 · t · δ / ε_allow)`.

**Approximate allowable strain** (conservative values derived from generic polymer property tables and snap-fit design guides; treat as upper bounds and reduce by about a third for FDM parts loaded across layer lines):

| Material | Allowable strain `ε_allow` |
| --- | --- |
| PLA (FDM) | 1.0–1.5% |
| PETG (FDM) | 1.5–2.0% |
| ABS / ASA (FDM) | 2.0–2.5% |
| PC (FDM) | 2.5–3.0% |
| Nylon / PA (FDM, dry) | 4–6% (conditioned nylon is tougher; it also swells) |
| PP (FDM) | 3–5% |
| TPU (FDM) | Well above 10%; TPU bends rather than snaps |
| Standard SLA resin | 1.0–1.5% (brittle; avoid thin snap arms) |
| Tough / ABS-like SLA resin | 2.0–3.0% |

**Worked example.** A PETG enclosure latch with a 1.5 mm beam, a 0.6 mm undercut, and a conservative allowable strain of 1.5%:

`L ≥ sqrt(1.5 × 1.5 × 0.6 / 0.015) = sqrt(90) ≈ 9.5 mm`

So make the beam at least 9.5 mm long from root to latch tip (10–12 mm is comfortable). At 0.5 mm undercut the same beam needs only about 8.7 mm. If the beam is too long for the enclosure, reduce the thickness to 1.2 mm and re-check the strain rather than shorting the beam.

---

## 7. Hole compensation, shrinkage, and scaling

Printed parts rarely match CAD to the last hundredth of a millimetre. There are two separate errors, and it helps not to confuse them:

1. **Hole size error:** small holes tend to print undersized on FDM (typically 0.1–0.3 mm on diameter, worse on small holes and with over-extrusion). Fix with slicer hole compensation or a CAD offset on holes.
2. **Material shrinkage:** the whole part comes out slightly smaller than modeled, more so with ABS/ASA, nylon, and some resins. Fix with slicer shrinkage/scale settings, a material profile, or by scaling the model.

**Typical shrinkage and hole error (starting points only):**

| Material / process | Typical linear shrinkage | Typical hole undersize on FDM | Starting compensation |
| --- | --- | --- | --- |
| PLA (FDM) | 0.2–0.5% | 0.1–0.2 mm (up to ~0.3 mm on larger holes) | XY hole compensation +0.05 to +0.10 mm, or model holes +0.1 mm on diameter |
| PETG (FDM) | 0.3–0.5% | 0.1–0.3 mm | +0.05 to +0.10 mm slicer hole compensation; add 0.05 mm more design clearance than PLA for sliding fits |
| ABS / ASA (FDM) | 0.5–0.8% (more if warping) | 0.1–0.3 mm | XY hole compensation +0.05 to +0.10 mm; enclose the printer; scale compensation only if the slicer lacks shrinkage control |
| TPU (FDM) | 0.3–0.8% | 0.1–0.4 mm | Generous clearance; flexible walls close up holes more than rigid ones |
| Nylon / PA (FDM) | 0.5–1.5% depending on grade | 0.1–0.3 mm | Dry filament, measure after conditioning; moisture swelling can cancel shrinkage |
| Standard SLA resin | 0.5–1.5% depending on resin and post-cure | 0.05–0.15 mm | Use the resin's shrink profile or the printer's built-in calibration; post-cure fully before measuring |
| Tough / ABS-like SLA resin | 0.5–1.5% | 0.05–0.15 mm | Same as standard resin; do not calibrate on "green" parts |

**How slicers expose the knobs** (names differ slightly by version; the idea is always the same):

- **PrusaSlicer, SuperSlicer, Slic3r:** *XY hole compensation* (positive values enlarge holes), *XY contour compensation* (positive values enlarge outer contours; small negatives shrink them), and *elephant's foot compensation* for the first layer.
- **OrcaSlicer, Bambu Studio:** *X-Y hole compensation* and *X-Y contour compensation*, plus *elephant's foot compensation*. OrcaSlicer also offers shrinkage compensation in its calibration tools.
- **UltiMaker Cura:** *Hole Horizontal Expansion* (positive enlarges holes; 0.05–0.10 mm is a common starting point) and *Horizontal Expansion* (applies to the whole XY outline; start at 0 or a small negative such as −0.05 mm), plus *Initial Layer Horizontal Expansion* for elephant's foot.

Compensation happens in the slicer, not in the STL. A model exported at nominal Ø 3.3 mm is still Ø 3.3 mm on disk even if the slicer opens it to 3.4 mm. Pick one place to compensate and stay there.

**A sane order of operations:**

1. Calibrate flow/extrusion multiplier and first layer first; no compensation setting fixes an over-extruding printer.
2. Print a hole coupon with your material and profile and measure it.
3. Apply slicer hole compensation (or a CAD hole offset, not both) so holes land on their modeled size.
4. Set **fit clearances** from the tables in this guide for the specific material pair.
5. Re-print the coupon and only then commit to the part.
6. For press fits, print a small boss first, test the metal part or mating piece, and adjust the interference by 0.05 mm steps.

**Elephant's foot:** the bottom 0.2–0.5 mm of an FDM print bulges outward. It narrows the bottom of holes and widens the base of walls. Use 0.1–0.2 mm of slicer elephant's-foot compensation, or add a 0.3–0.5 mm chamfer to the bottom edges of the model. Printed parts that sit flush on the bed (lids, plates) are the most sensitive.

---

## 8. Calibration workflow

1. **Print a tolerance coupon** on the exact printer, filament spool, and slicer profile you will use for the part. A coupon takes a few minutes; a reprint of an enclosure takes hours. If you need one, prompt 38 in [prompt-pack.md](prompt-pack.md) describes a coupon with stepped holes, pins, bearing and insert test bores, and a snap-test cantilever.
2. **Measure with calipers.** For holes, measure across several angles and record the smallest and largest diameter (ovality matters). Use pin gauges or the shank of a drill bit if you have them. Measure outside dimensions too, so you can separate hole undersize from overall shrinkage.
3. **Write down the result** against the modeled value. Example log:

   | Date | Printer | Material / brand | Nozzle / layer | Modeled hole | Measured hole | Action |
   | --- | --- | --- | --- | --- | --- | --- |
   | 2026-12-25 | FDM-A, 0.4 mm | PLA, brand X | 0.4 / 0.20 | 3.40 mm | 3.21 mm | +0.10 mm XY hole compensation, re-test |
   | 2026-12-25 | FDM-A, 0.4 mm | PETG, brand Y | 0.4 / 0.20 | 6.50 mm | 6.34 mm | +0.08 mm hole compensation; slip fit to 6 mm shaft is snug |

4. **Apply one compensation** (slicer or CAD), re-print the coupon, and confirm the holes land within about ±0.05 mm of target.
5. **Pick clearances from your measured coupon**, not from this guide alone, using the fit classes in section 2 as the starting row.
6. **Test press fits on a single boss** before printing the full housing. Test heat-set inserts on a scrap boss at the same time.
7. **Re-calibrate when anything changes:** new filament brand, new spool with different moisture, nozzle change, layer height change, different slicer version, or a part much larger than the coupon (large parts shrink and warp more).

---

## 9. Minimum walls, pins, holes, and feature sizes

These are manufacturability floors, not fit tolerances. Below them, a feature may not form at all, or forms so weakly that it fails in handling.

| Feature | FDM, 0.4 mm nozzle | FDM, 0.25 mm nozzle | SLA, 0.05 mm layer |
| --- | --- | --- | --- |
| **Minimum wall** (will print, fragile) | 0.8 mm (2 perimeters) | 0.5 mm (2 perimeters) | 0.6–0.8 mm |
| **Recommended wall** (general parts) | 1.2–1.6 mm | 0.75–1.0 mm | 1.0–1.5 mm |
| **Structural / load-bearing wall** | 2.0–3.0 mm with 3–4 perimeters | 1.5–2.0 mm | 1.5–2.5 mm (use tough resin for loads) |
| **Minimum pin or post Ø** | 1.6–2.0 mm (2.5 mm safer) | 1.0–1.2 mm | 0.6–0.8 mm (1.0 mm safer) |
| **Minimum clean through-hole Ø** | 1.5–2.0 mm | 0.8–1.0 mm | 0.5–0.8 mm |
| **Minimum gap between separate features** | 0.4–0.5 mm | 0.25–0.3 mm | 0.2–0.3 mm |
| **Embossed / engraved stroke width** | 0.8 mm | 0.5 mm | 0.3–0.4 mm |
| **Engraving / emboss depth** | 0.4 mm (2 layers at 0.2 mm) | 0.25–0.3 mm | 0.2–0.3 mm |
| **Boss wall around an M3 heat-set insert** | ≥ 1.5 mm | ≥ 1.5 mm | ≥ 1.2 mm (mechanical or nut pocket preferred) |
| **Minimum snap-beam thickness** | 1.0 mm (2–3 perimeters) | 0.75 mm | 0.8 mm (tough resin only) |

Additional rules that keep small parts printable:

- **Rule of two perimeters.** A wall thinner than two nozzle widths may print as a single wobbly line or not at all. For a 0.4 mm nozzle, 0.8 mm is the floor and 1.2 mm is where walls start to feel solid.
- **Coplanar and tangent faces bite CSG.** In millmesh, cuts that land exactly on an existing face or are tangent to a curved wall can produce slivers or a `watertight: false` result. When you do not need a zero-clearance cut, extend cutters 0.5–1 mm past the surface they cut through rather than stopping flush, and offset tangent features by a visible amount. Check the watertight flag after every build.
- **Curved surfaces are faceted.** A cylinder with 32 segments is about 0.6% short of a true circle in area, and a tight tessellation can turn a "nominal 4.0 mm" hole into a few hundredths smaller. When a fit is critical, model the hole to the measured target and check the printed coupon rather than blaming the kernel.
- **First-layer squish closes small holes.** If a hole starts right at the bed, the first-layer squish narrows it. Add a 0.3–0.5 mm chamfer at the bottom of bed-touching holes, or start the hole 0.2 mm above the bed with a small sacrificial cap.
- **Sharp inside corners concentrate stress.** Heat-set bosses, snap roots, and bracket corners benefit from ribs, gussets, or local thickening, since millmesh does not provide a fillet operation in 0.1.0.

---

## 10. Where these numbers come from

No single authority publishes "the" clearance table for 3D printing, and none of the numbers above were copied verbatim from one source. They are rounded, practical starting ranges synthesized from the following kinds of sources, cross-checked against each other:

- **Slicer documentation:** the Prusa Knowledge Base and PrusaSlicer documentation (XY hole and contour compensation, elephant's foot compensation), the Slic3r manual, UltiMaker Cura documentation (Horizontal Expansion and Hole Horizontal Expansion), and OrcaSlicer / Bambu Studio documentation (X-Y hole and contour compensation, shrinkage calibration).
- **Printer-maker and community fit guides:** calibration and fit-test articles from Prusa Research and other printer manufacturers, and widely reproduced community tolerance tests such as CNC Kitchen's clearance tests and heat-set insert pull-out tests.
- **Heat-set insert maker datasheets:** Ruthex, McMaster-Carr, and similar vendors publish recommended hole diameters and boss dimensions for their specific inserts. These vary by insert line (standard, short, mini) and take precedence over the starting points here.
- **Mechanical engineering tables:** *Machinery's Handbook* and *Shigley's Mechanical Engineering Design* for standard fastener clearance holes, preferred fits and tolerances, and thread-forming screw pilot sizes; published snap-fit design guides (such as Bayer's snap-fit design manual) for cantilever strain equations and allowable-strain practice.
- **Bearing makers' dimension tables:** for example SKF's published bearing bore, outside diameter, and width data, against which housing fits are tuned.
- **Resin suppliers' accuracy statements and SLA guides:** Formlabs, Elegoo, Anycubic, and similar resin makers publish shrinkage and tolerance figures for their materials; post-cure shrinkage varies by resin and exposure profile.
- **General 3D-printing practice** from maker communities and manufacturer knowledge bases for minimum wall thickness, minimum hole and pin sizes, overhang angles, and text sizing.

Treat every number as a hypothesis to test on your own machine. Record what your printer actually does, and update the number you trust.

---

## See also

- [prompt-pack.md](prompt-pack.md) — prompt 38 builds a tolerance test coupon; other prompts call out where clearance matters.
- [glossary.md](glossary.md) — definitions of per-side clearance, boss, snap fit, heat-set insert, tessellation, and related terms.
- [../docs/FAQ.md](../docs/FAQ.md) — how millmesh's tolerances, watertight check, and CSG behave.

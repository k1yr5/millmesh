# millmesh extras

Practical companion material for people and agents who model with millmesh: what to ask for, what fits on a real printer, and what the words mean.

The core documentation (in the repository root, `docs/`, and `examples/`) explains how to install and use millmesh. Everything here sits alongside it and is useful even if you drive millmesh entirely through an MCP client and never read the source.

## What is in this folder

| File | What it is | Start here if you want to... |
| --- | --- | --- |
| [prompt-pack.md](prompt-pack.md) | 40 natural-language modelling briefs for coding agents, grouped into six categories. Each prompt includes suggested dimensions in millimetres and the CSG operations it needs. | Get a part modelled end to end — an enclosure, bracket, adapter, stand, gear, or test coupon — without writing the brief yourself. |
| [print-tolerances.md](print-tolerances.md) | A practical fit guide for FDM and SLA printing: clearance classes, press and slip fits, snap fits, M3/M4/M5 heat-set inserts, thread-forming screws, nut traps, hole compensation, shrinkage, and minimum walls and features. | Make a printed part actually fit: choose clearances, size a boss, or debug why a hole came out too tight. |
| [glossary.md](glossary.md) | Plain-language definitions of kernel, file-format, and printing terms: B-rep versus mesh, watertight and manifold, CSG and BSP trees, SDFs, normals, winding order, binary versus ASCII STL, OBJ, unit conventions, and more. | Learn the vocabulary, or settle an argument about what "watertight" or "per-side clearance" really means. |

## How the three fit together

A typical modelling session uses all three in a loop:

1. **Pick or adapt a brief.** Choose a prompt from [prompt-pack.md](prompt-pack.md). Replace the suggested dimensions with your own measurements, and keep the reporting request at the end so the agent proves the result is watertight before exporting.
2. **Check the fits.** Anywhere the part mates with something else — a lid lip, a bearing, a heat-set insert, a snap tab — take the starting clearance from [print-tolerances.md](print-tolerances.md) and put it in the brief as an explicit number. Per-side versus diametral is the most common mix-up; the guide's first section walks through the arithmetic.
3. **Check the vocabulary when something is unclear.** If a build reports `watertight: false`, the [glossary](glossary.md) entries on watertight, T-junctions, slivers, and winding order explain what the kernel is checking and what it is not checking.
4. **Calibrate on your own printer.** Print the tolerance coupon described in prompt 38 and follow the calibration workflow in [print-tolerances.md](print-tolerances.md) before committing to a tight-fit part. Every printer, filament, resin, and slicer profile differs.
5. **Inspect before printing anything expensive.** millmesh reports metrics and checks closure; it is not a slicer and does not look for self-intersections or zero-thickness walls. Open the exported STL in a slicer or mesh viewer, check scale and orientation, then print.

## The prompt pack at a glance

| Category | Prompts | What the prompts exercise |
| --- | --- | --- |
| A. Enclosures & cases | 1–8 | Shell minus cavity, bosses, lids, lips, ports, vents, snap tabs |
| B. Brackets & mounts | 9–16 | Plates, ribs, gussets, fastener patterns, bearing and motor bores |
| C. Adapters & bushings | 17–22 | Stepped and barbed spigots, cones, hex flats, press-fit sleeves |
| D. Stands & holders | 23–28 | Angled supports, shelves, dividers, hole grids, reinforcing gussets |
| E. Gears & mechanical parts from primitives | 29–34 | Root cylinder plus repeated tooth blocks, bores, keyways, lightening holes |
| F. Cutouts, hole arrays & print-ready parts | 35–40 | Repeated cutters, staggered patterns, tolerance coupon, snap-fit family |

Every entry keeps to the millmesh 0.1.0 feature set: box, sphere, cylinder, cone, torus, wedge, extrude/prism, and revolve primitives; translate, rotate, scale, and mirror transforms; `union`, `difference`, and `intersection` booleans; measurements; and STL/OBJ export. The prompts do not ask for fillets, modelled threads, or a gear generator — where a real part uses those, the brief says what to build instead (angled chamfer cuts, clearance bores, insert bosses, or teeth assembled from boxes).

## A note on the numbers

All dimensions are in millimetres, matching millmesh's 1 unit = 1 mm convention. Suggested dimensions are realistic starting points, not certified drawings; verify mating parts against the real component before printing.

The tolerance tables are rounded starting ranges synthesized from slicer documentation (PrusaSlicer/Slic3r, Cura, OrcaSlicer/Bambu Studio), printer-maker calibration guides, insert and bearing datasheets, and standard mechanical engineering references. Section 10 of [print-tolerances.md](print-tolerances.md) names the sources. **Your machine is the authority:** print a coupon, measure it with calipers, and adjust once, in one place.

## Contributing to extras

Improvements are welcome — see the issue forms under `.github/ISSUE_TEMPLATE/` and the pull request template. A few things make extras contributions easy to merge:

- **Tested numbers beat copied tables.** If you propose a tolerance change, say what printer, nozzle, layer height, material, and slicer profile produced it.
- **Keep prompts inside the engine.** Prompts should work with primitives, transforms, CSG, and the file formats millmesh actually supports, and should end with a request to check watertightness and report metrics.
- **Name sources generically.** "PrusaSlicer documentation" or "insert vendor datasheet" is enough; avoid pasting long passages from copyrighted sources.
- **Keep the warnings.** The "machines differ, print a coupon" warning and the "watertight is not the same as printable" caveat should survive any edit.
- **Define terms with examples.** A good glossary addition says what a term means, why it matters in millmesh, and the mistake it prevents.

## Related

- [../README.md](../README.md) — installation, CLI, `.mm` DSL, MCP server, and library quick starts.
- [../docs/DSL_GUIDE.md](../docs/DSL_GUIDE.md) — tutorial for the `.mm` scene language that the prompts are ultimately written in.
- [../docs/FAQ.md](../docs/FAQ.md) — precision, CSG robustness, units, and printing workflow questions answered in depth.
- [../examples/](../examples/) — runnable example scenes to copy and adapt.
- [../CHANGELOG.md](../CHANGELOG.md) — what shipped in each release.
- [../CONTRIBUTING.md](../CONTRIBUTING.md) — ground rules, development setup, and the contribution workflow.
- [../SECURITY.md](../SECURITY.md) — how to report vulnerabilities and how to handle untrusted model files.
- [../CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) — community expectations.

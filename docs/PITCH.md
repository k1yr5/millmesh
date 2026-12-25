# millmesh — Pitch Kit

Copy for launch posts, README headers, social bios, and directory listings.
Everything here is original and MIT-licensed with the rest of the repo.

---

## 10 taglines

1. **A 1 MB CAD kernel for your agent.**
2. **CAD that fits in a context window.**
3. **From prompt to printable STL — zero crates, zero browser.**
4. **Your agent's first real CAD kernel.**
5. **Think in solids. Export in millimetres.**
6. **Booleans, meshes, millimetres — one tiny Rust binary.**
7. **Headless CAD that checks its own work.**
8. **Watertight by default, agent-native by design.**
9. **Cut, join, measure, export. millmesh does the solid part.**
10. **Stop describing shapes. Start shipping parts.**

### Short variants (for bios and badges)

- **millmesh** — sub-2 MB pure-Rust parametric 3D engine for AI agents.
- **millmesh** — `.mm` in, watertight STL out. CLI + MCP, std-only.
- **millmesh** — a CAD kernel small enough to vendor, sharp enough to ship.

---

## 3 blurbs (each ≤ 280 characters)

### A. For agent users (MCP / CLI)

> millmesh gives AI agents a real CAD kernel: primitives, transforms, CSG booleans, measurements, STL/OBJ import-export and a tiny .mm DSL behind a CLI and MCP server. Pure Rust, zero crates, sub-2 MB. No browser, no GUI, no Python venv.

### B. For Rust developers (library / crate)

> millmesh is a std-only Rust library and binary for headless parametric 3D modeling. Build watertight triangle meshes from box, cylinder, sphere and extrude primitives, combine them with CSG booleans, measure volume and surface area, and export STL or OBJ in milliseconds.

### C. For makers and 3D printing

> Write parts as plain-text .mm files, let your agent build and measure them, and export print-ready STL in millimetres. millmesh checks watertightness at the kernel so broken meshes fail on your machine, not on the printer. One small binary, fully offline.

---

## Usage notes

- **GitHub "About" description:** A 1 MB CAD kernel for your agent. Pure-Rust parametric 3D modeling: primitives, CSG, STL/OBJ, `.mm` DSL, CLI and MCP. Zero crates.
- **Primary tagline everywhere:** "A 1 MB CAD kernel for your agent."
- **Claims policy:** "1 MB" refers to the order of magnitude of the release binary (sub-2 MB target); "zero crates" means zero third-party dependencies; "watertight" means the kernel's own manifold check passes, not a guarantee against every downstream slicer quirk. Prefer "target" or "measured" with a real number if you quote an exact byte size.
- **Do not say:** "replaces Blender / OpenSCAD / CadQuery" or "production-grade B-rep". millmesh is a focused mesh kernel and the docs say so.

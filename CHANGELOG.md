# Changelog

All notable changes to millmesh are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0.0, minor versions may change or extend the DSL, CLI, MCP tools, and public API; such changes are always listed here.

## [Unreleased]

### Fixed

- ASCII STL import accepts a leading UTF-8 byte-order mark. Files written by PowerShell 5.1 `-Encoding UTF8` or Notepad start with `EF BB BF`, which made `millmesh info` and DSL `import()` reject valid ASCII STL with `unrecognized STL`. The BOM is skipped before sniffing for `solid`; binary STL detection is unchanged because it still requires the exact `84 + 50*n` size first, so a binary header that starts with those bytes is not shifted.
- STL import now welds vertices that are within the 1e-6 tolerances but land in different quantization cells. The importer deduplicated on the integer grid from `quantize` alone, so copies of a corner such as `0.0000004` and `0.0000006` stayed separate and a valid ASCII STL cube came back with 16 vertices and `watertight: false`. Both ASCII and binary STL now canonicalize vertices with neighbour lookup (same helper CSG uses) before building the mesh, and faces that collapse after welding are dropped.
- The REPL ignores brackets inside `/* ... */` block comments when deciding whether an expression continues on the next line. A comment like `/* ( */` used to keep the buffer open, so the following lines were merged into one program and `:` commands such as `:vars` failed to parse.
- The "question 11" links in `docs/DSL_GUIDE.md`, `docs/FAQ.md` and `docs/SHOWCASE.md` now point at the anchor the FAQ heading actually generates (`#11-my-boolean-result-has-artifacts-or-watertight-false-what-now`); the old target stopped at the top of the page. `tests/docs.rs` now fails when an internal markdown anchor link does not resolve.

User-visible changes merged after 0.1.0 are recorded here until the next release.

## [0.1.0] - 2026-12-25

The first public release: a small, dependency-free, headless 3D modeling kernel that agents and people can drive from a terminal, an MCP client, a `.mm` scene file, or Rust.

### Added

- **Mesh kernel**
  - Indexed triangle mesh (`f64` vertices, `u32` triangle indices) with outward, counter-clockwise winding and normals computed on demand, so cached normal data can never go stale.
  - Rigid and affine transforms: translate, rotate about fixed axes, scale, and mirror. Reflections and negative scales reverse winding so solids keep outward-facing normals and positive signed volume.
  - Measurements: volume (signed and absolute), surface area, triangle and vertex counts, axis-aligned bounding box, and face and area-weighted vertex normals.
  - Watertightness check: vertices are canonicalized with a 27-neighbour spatial hash at a default `2e-6` Euclidean tolerance (matching the CSG weld tolerance; `is_watertight_with_tol` takes a custom value) and every directed triangle edge must appear exactly once with exactly one opposite edge; degenerate faces, repeated indices and zero-area triangles fail the check.
- **Parametric primitives**
  - `box`, `sphere`, `cylinder`, `cone`, `torus`, and `wedge` primitives with configurable radii, heights, and segment counts (3–4096), each returning a closed mesh with consistent outward winding. `box`, `cylinder`, `cone`, `wedge`, and `extrude` are grounded at the origin and grow into +X, +Y, +Z; `sphere` and `torus` are centred on the origin.
  - `extrude` (aliased as `prism`) for simple 2D polygons, including concave outlines, triangulated by ear clipping and extruded from z = 0 to the given height.
  - `revolve` for closed `(r, z)` profiles around the Z axis, keeping the profile's own z coordinates and collapsing points with r = 0 onto the axis to form solid bodies with a floor.
- **Constructive solid geometry**
  - `union`, `difference`, and `intersection` booleans on closed meshes using BSP trees, with `f64` geometry, a `1e-6` plane/weld tolerance, and flat faces kept flat instead of resampled onto a voxel grid.
  - Errors for degenerate operands (empty meshes, zero-area triangles, zero-volume sheets); a valid but empty intersection returns an empty mesh.
- **File formats**
  - Binary STL export (80-byte header, little-endian triangle count, 50 bytes per triangle) and ASCII STL export with computed facet normals.
  - STL import (binary and ASCII, auto-detected from the data); duplicate vertices are welded on a `1e-6` grid and normals are recomputed from the geometry.
  - Wavefront OBJ export with triangulated faces and flat per-face normals (`f v//vn v//vn v//vn`).
- **`.mm` scene DSL**
  - Plain-text scene files with variables for parametric dimensions, chaining, primitives, transforms (`translate`, `rotate`, `scale`, `mirror`), CSG operations (`union`/`add`, `sub`/`subtract`/`difference`, `intersect`/`intersection`), STL import, and `print` and `export` statements, so a part and the numbers that drive it live in one reviewable file.
  - Own lexer, recursive-descent parser, and evaluator with located error messages; no loops, user-defined functions, conditionals, or constraint solver in 0.1.0.
- **Command-line interface**
  - Single `millmesh` binary for headless work: `millmesh run <scene.mm> [--out <dir>]` runs a scene and exports its files, `millmesh eval` evaluates DSL code and prints the result, `millmesh info <model.stl>` prints STL metrics as JSON, `millmesh repl` opens an interactive DSL shell, and `millmesh mcp` starts the MCP server.
- **MCP server**
  - Model Context Protocol server speaking JSON-RPC 2.0 over stdio (newline-delimited, with `Content-Length` framing accepted for LSP-style clients), exposing four tools: `model_dsl` (run DSL source in an isolated temporary directory and return printed output, exported files, and metrics), `export_stl` (evaluate DSL and return binary or ASCII STL bytes, optionally saving them to a path), `mesh_info` (measure a mesh from DSL source, base64 STL, or an STL path), and `csg` (union, difference, or intersection of two DSL mesh expressions). Replies are compact JSON.
- **Library**
  - `millmesh` Rust crate (Rust 1.74+, 2021 edition) with no third-party dependencies: `std` only, including its own JSON codec, DSL parser, CLI argument handling, and MCP transport.
  - Release profile tuned for a small stripped binary (`opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`).
- **Documentation and examples**
  - README with installation, CLI, DSL, MCP, and library quick starts; worked `.mm` scenes under `examples/`; FAQ, comparison notes, and launch copy under `docs/`.
  - `extras/` with a 40-prompt modelling pack for coding agents, practical FDM/SLA clearance and tolerance tables, and a glossary of mesh, CSG, and file-format terms.
- **Community and project files**
  - Issue forms for bug reports, feature requests, and model gallery submissions, plus a pull request template.
  - Contributor Covenant 2.1 code of conduct, security policy, and this changelog.

### Known limitations

- Triangle-mesh kernel only: no B-rep surfaces, STEP import/export, fillets, chamfers, or shells in this release.
- CSG is sensitive to coplanar and near-tangent faces, mixed coordinate scales far outside millimetres, and very deep or adversarial meshes, which can hit recursion limits or produce a non-watertight result.
- STL stores single-precision coordinates, so features at micron scale are not preserved on export.
- The `.mm` language covers variables, sequencing, CSG, and export; general-purpose programming constructs, loops, and constraint solving are not part of 0.1.0.

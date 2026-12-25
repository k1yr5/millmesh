# Security Policy

millmesh is a small, offline, standard-library-only modeling tool. It parses text and binary files, runs geometric algorithms, and writes mesh files. It has no third-party dependencies, no network code, and no background services. That keeps the attack surface small, but untrusted input still reaches parsers, a recursive CSG kernel, and an MCP server that an AI agent may drive. This page explains which versions get fixes, what we treat as a vulnerability, how to report one, and how to run millmesh on files you did not create.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x (latest release: 0.1.0) | Yes. Security fixes land in the latest 0.1.x release. |
| Earlier pre-release snapshots and unreleased commits | No. Please reproduce on the latest release or `main` before reporting. |

## Reporting a vulnerability

**Please do not open a public issue, discussion, or pull request for a suspected vulnerability.**

Use GitHub's private vulnerability reporting on this repository:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability** and fill in the advisory form.

If private reporting is unavailable to you, open a minimal public issue that asks the maintainers for a private channel, and share no exploit details until one is arranged.

A useful report includes:

- **Affected version or commit** and the interface involved: CLI, MCP server, `.mm` DSL, STL import/export, OBJ export, or the Rust library.
- **Environment**: operating system, architecture, and how you built millmesh (release binary or `cargo build`).
- **Minimal input**: the crafted STL, `.mm` scene, JSON-RPC message, or API call sequence. Keep it as small as possible; for binary files, describe the structure or attach a short hex dump if you cannot attach the file.
- **Observed behaviour**: crash, panic message, hang, memory growth, wrong file written, or whatever else happened.
- **Impact**: what an attacker gains or what a victim loses. Denial of service, file overwrite, and agent-context injection are all interesting to us.
- **Any mitigation** you found.

### What to expect

- We aim to acknowledge a report within **3 business days** and to give an initial assessment within **10 business days**.
- We will keep you updated as we confirm the issue, prepare a fix, and coordinate disclosure. Timelines depend on severity and complexity, and we will tell you if one slips.
- Our default disclosure date is **90 days** after the report, or sooner once a fixed release is available. We are happy to credit you in the release notes and advisory unless you prefer otherwise.

## Scope

### In scope

- **Parsing untrusted files**
  - Binary and ASCII STL import: hostile triangle counts, truncated or oversized records, inconsistent facet data, non-finite coordinates (`NaN`, `Infinity`), huge or malformed `solid` names, and inputs that try to blur the binary/ASCII detection.
  - `.mm` DSL source: deeply nested or recursive constructs, integer or float overflow and underflow, division or modulo by zero, malformed numeric literals, unterminated strings or comments, and expressions that expand into an unreasonable number of solids or operations.
  - JSON-RPC / MCP messages: malformed JSON, wrong or missing types, unexpected or deeply nested fields, request floods, and oversized payloads.
- **Resource exhaustion**
  - Inputs that are small on disk but cause unbounded memory allocation, excessive CPU time, or stack exhaustion. Examples include a tiny binary STL header that claims billions of triangles, a scene that turns a compact expression into a huge mesh or an enormous CSG tree, or coordinate values far outside the millimetre range that make BSP splitting pathological.
  - A hang, abort, or panic triggered by crafted input where the tool is expected to return an error. Rust rules out memory corruption here, but with `panic = "abort"` in release builds an unexpected panic still terminates the whole process.
- **Filesystem and sandbox boundaries**
  - Export or file-writing paths that write outside the destination the caller selected, or paths that are not confined as intended: the DSL `export` and `import` statements, `export_stl`'s optional `save_path`, and `mesh_info`'s `path` argument. Untrusted scene or MCP input should not be able to read or overwrite files beyond the working or output directory the caller chose.
  - Any way for untrusted model content to make the MCP server or an agent using it run commands or touch files beyond the modelling tools' intended job.
- **Prompt injection carried by model files**
  - Names and comments stored in model files, such as ASCII STL `solid` names or the free-text 80-byte binary STL header, are attacker-controlled. If millmesh or an agent workflow passes that text into an LLM context without framing it as untrusted data, treat it as a security issue and tell us how the text reaches the model.
- **Dependency and build integrity**
  - The crate is standard-library only. A change that silently adds a third-party dependency, or a bypass of the release profile that weakens the documented build, is worth reporting.

### Out of scope

- **Clean errors on bad input.** An invalid file that produces a clear error message is working as intended.
- **Physical or engineering safety.** millmesh is not certified for safety-critical, medical, or food-contact use. A design that fails mechanically, does not fit, or is unsafe when printed or machined is not a software vulnerability. Always inspect exported meshes in your slicer or viewer before fabrication.
- **Slicer, firmware, or printer behaviour**, including how third-party software interprets a watertight millmesh export.
- **Threats that already assume control of the machine**, such as a local attacker editing your `.mm` files, replacing the `millmesh` binary, or controlling the agent host that spawns the MCP server.
- **Social engineering** and denial-of-service attacks that require enormous bandwidth or unrestricted network exposure of a stdio-only server.

## Using millmesh on untrusted input

millmesh is designed to be safe to run on files you did not author, provided you give it the same care as any other file parser.

- **Sandbox and budget.** Run the CLI on untrusted models inside a container or sandbox with memory, CPU, and wall-clock limits, and without access to credentials or unrelated files. Treat any timeout or kill as a failed parse, not as something to retry with more resources.
- **Keep the MCP server local.** The MCP server speaks JSON-RPC over stdio and is meant to be spawned by an agent host you trust. Do not expose it to untrusted network clients, and do not let an agent point it at directories you would not let the agent edit itself.
- **Treat agent-written scenes as code.** A `.mm` file written from a natural-language prompt is input you have not reviewed. `model_dsl` runs DSL source in an isolated temporary directory; prefer having the agent measure the result and export into a dedicated output folder, or return STL bytes over MCP (`export_stl`) instead of writing files at all. Use absolute paths for exports and stay inside the project directory you trust.
- **Prefer returned bytes over server-side paths.** When an MCP client does not need the server to touch disk, call `export_stl` without `save_path` and `mesh_info` with inline DSL source or `stl_base64` instead of `path`. That keeps untrusted requests away from the server's filesystem.
- **Inspect before you print.** Check the metrics: watertight flag, volume, triangle count, and bounding box. A watertight flag means the triangle topology closes; it does not prove the part is free of self-intersections, zero-thickness walls, or features below your printer's resolution.
- **Do not feed raw file metadata to a model.** If you are building an agent workflow on top of millmesh, strip or clearly delimit names and headers copied from untrusted ASCII STL or binary STL files before they enter an LLM prompt.

## Design notes

- **Zero third-party dependencies.** `Cargo.toml` has no dependencies, so the supply-chain surface is the Rust standard library and the toolchain, not a tree of external crates.
- **Explicit errors over silent repair.** The parsers and CSG operations return `Result` errors for malformed or degenerate input; the watertight check reports the true topology instead of patching it.
- **Bounded precision assumptions.** CSG plane tests and vertex welding assume coordinates in a millimetre-like range (roughly `0.1` to `1000`). Inputs far outside that range can degrade both accuracy and speed; scaling or rejecting them belongs in the caller's validation.
- **No telemetry, no network.** millmesh does not phone home, fetch remote content, or open sockets. The only files it reads and writes are the ones you name.

## Disclosure policy

We follow coordinated disclosure. Once a report is confirmed, we prepare a fix, add regression tests where practical, and publish a GitHub security advisory with the release that contains the fix. Reporters are credited by name or handle unless they ask not to be. Please give us a reasonable window to ship a fix before publishing details of your own.

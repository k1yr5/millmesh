# millmesh — 45-Second Demo Recording Script

**Working title:** *A 1 MB CAD kernel for your agent.*
**Length:** 45.0 seconds · **Format:** 1920×1080, 30 or 60 fps, H.264/MP4 ·
**Audio:** optional soft music bed + optional voiceover (both scripts below).
**Audience:** developers who run coding agents and want real 3D output without
installing a desktop CAD stack.

> **Before you record:** Every command, flag, and scene below matches the
> shipped `millmesh 0.1.0` binary. The five `.mm` scenes are copied verbatim
> from [SHOWCASE.md](SHOWCASE.md), and every number in the shot list comes from
> running those exact scenes with the release binary. Because the scenes are
> grounded at `z = 0` and use semicolons, they run as printed with
> `millmesh run <name>.mm --out out`. Re-run them on your machine before
> recording and use the live printed values if your build differs.

---

## One-line concept

A terminal and an STL viewer, side by side. In 45 seconds an agent writes plain
text, runs one tiny binary, and produces measured, watertight, printable parts
— then does it again over MCP.

---

## Pre-roll checklist (do this before recording)

- [ ] `cargo build --release` has finished. You will show the real binary size
      live once: on macOS/Linux copy the binary to `demo/millmesh` and run
      `ls -lh millmesh`, or run `ls -lh ../target/release/millmesh`; on Windows
      use `Get-Item ..\target\release\millmesh.exe | Select Length` (the current
      Windows build measures **359,424 bytes / 351 KiB**; record whatever your
      build prints). Use the live number in the caption; do not hardcode a byte
      count that the take does not show.
- [ ] Create a clean `demo/` folder and copy the five complete scenes from
      [SHOWCASE.md](SHOWCASE.md) into it: `bracket.mm` (§1), `stand.mm` (§2),
      `dice.mm` (§3), `vase.mm` (§4), and `enclosure.mm` (§5).
- [ ] Make `millmesh` easy to type in the recording: from `demo/`, either run
      `export PATH="$PWD/../target/release:$PATH"` (macOS/Linux) or copy
      `millmesh.exe` from `..\target\release\` into `demo\` and call
      `millmesh.exe`. The choreography below assumes `millmesh` resolves on
      `PATH` while the working directory is `demo/`.
- [ ] Pre-build all five scenes once to warm up and confirm each prints
      `"watertight":true`. Delete the generated `out/` folder afterwards so
      the recording shows it being created (`run --out out` creates it
      automatically, including nested folders).
- [ ] Current measured values for the exact scenes:
      - `bracket.mm`: volume `24611.70132346929` mm³, bbox `[60, 34, 44]`,
        7,134 triangles, `out/bracket.stl` = 356,784 bytes. Release run ≈ 0.1 s.
      - `stand.mm`: volume `223810.77992277997` mm³, bbox `[72, 84, 74]`,
        212 triangles, `out/stand.stl` = 10,684 bytes. Release run ≈ 0.03 s.
      - `dice.mm`: volume `7829.662333333326` mm³, bbox `[20, 20, 20]`,
        4,824 triangles, `out/dice.stl` = 241,284 bytes. Release run ≈ 0.5 s.
      - `vase.mm`: volume `103601.26096320013` mm³, bbox `[68, 68, 90]`,
        500 triangles, `out/vase.stl` = 25,084 bytes. Release run ≈ 0.02 s.
      - `enclosure.mm`: volume `35824.06993629707` mm³, bbox `[90, 64, 30]`,
        1,928 triangles, `out/enclosure.stl` = 96,484 bytes. Release run ≈ 0.1 s.
- [ ] STL viewer (PrusaSlicer, OrcaSlicer, or any dark-themed STL viewer) open
      on the right 40% of the screen, dark background, metric units (mm),
      grid visible. If your viewer is slow to load files, pre-open the STLs in
      tabs before recording and switch tabs on cue; the geometry on screen must
      be from the file the terminal just exported.
- [ ] Terminal on the left 60%: dark theme matching the brand (`#0B0E14`
      background, `#FFB020` accent), font size ≥ 20 pt, short prompt
      (`~/demo $`), clean scrollback, cursor blinking.
- [ ] Notifications off, clock hidden, browser bookmarks hidden.
- [ ] Record at 60 fps if possible; 30 fps is fine. Capture at 1920×1080.

**Visual system:** background `#0B0E14`, panels `#0D1119`, text `#F4F7FC`,
muted `#8A9AB3`, accent `#FFB020`, amber gradient `#FFC24A → #F59A0A`.
Typography: Inter or system sans for captions, JetBrains Mono / Consolas for
terminal and code. Burned-in captions at 32–36 px, lower third or top center,
never over terminal output that matters. Use the existing `assets/banner.svg`
and `assets/social-preview.svg` for cards.

---

## Shot list (45.0 s)

| Time | Shot | On screen | Caption (burned in) |
|---|---|---|---|
| **0:00.0–0:02.5** | Cold open | Terminal already open in `demo/`, cursor blinking on an empty prompt. Cut or fade in title overlay over the dark terminal: **millmesh** wordmark + amber cube icon, tagline "A 1 MB CAD kernel for your agent." | *(title card carries the tagline)* |
| **0:02.5–0:05.0** | The binary | Type `ls -lh millmesh` (or `ls -lh ../target/release/millmesh`; on PowerShell, `Get-Item ..\target\release\millmesh.exe \| Select Length`). A real size appears (351 KiB for the current Windows build). Hold 2 s. `clear`. | "One pure-Rust binary. Zero crates. Standard library only." |
| **0:05.0–0:10.5** | The scene | `cat bracket.mm`. Frame the top parameter block (`w = 60;`, `t = 6;`, `hole_r = 2.3;`) and the final chained `part = body.difference(...)` lines. If the file is too long for 5.5 s, show `head -n 20 bracket.mm` and cut to the build. | "A part is a plain-text `.mm` scene: variables, primitives, booleans." |
| **0:10.5–0:16.5** | Build + measure | Type `millmesh run bracket.mm --out out` and press Enter. A one-line compact JSON object prints (`{"volume":24611.70132346929,"surface_area":10134.175394512496,"triangles":7134,"vertices":3561,"watertight":true,"bounding_box":{"min":[0,0,0],"max":[60,34,44],"size":[60,34,44]}}`), followed by `exported out/bracket.stl (stl-binary, 356784 bytes)`. Zoom toward `"watertight":true`, `"volume"`, and the `exported out/bracket.stl` line. | "Build → CSG → measure, in milliseconds. Watertight: true." |
| **0:16.5–0:22.5** | The bracket | Cut to the viewer pane (or full-screen viewer for 2 s): `out/bracket.stl` fresh off the export. Orbit slowly 30–40° so the upright, the four M4 holes, and the base are all readable. Chips fade in: `out/bracket.stl` · `binary STL` · `watertight: true` · `≈ 24.6 cm³` · `7,134 triangles`. | "An L-bracket with four real holes — printed straight from the STL." |
| **0:22.5–0:27.0** | Second part | Back to terminal: type `millmesh run stand.mm --out out`. The compact JSON prints (`"volume":223810.77992277997`, `"watertight":true`, bbox size `[72,84,74]`, 212 triangles) and `exported out/stand.stl (stl-binary, 10684 bytes)`. Highlight `"watertight":true` and the volume. | "Different part, same tiny binary: a wedge phone stand with a lip and cable notch." |
| **0:27.0–0:32.5** | The stand | Cut to viewer: `out/stand.stl`. Orbit to show the sloped cradle, the raised front lip, and the cable channel at front center. Slow push-in on the lip. Chips: `out/stand.stl` · `wedge + lip + 1 cut` · `≈ 223.8 cm³`. | "Wedge. Lip. One cut. Done." |
| **0:32.5–0:38.0** | The agent loop | Split terminal or second window: start `millmesh mcp` — **it prints nothing at startup** (stdout is protocol-only). Hold 0.6 s on the empty cursor, then switch to the agent host (Claude Desktop/Code, Codex, Cursor, OpenCode, or any MCP client) and show a real `tools/call` for `model_dsl`: *"Make the bracket 4 mm wider and measure it."* Show the structured JSON response — `"watertight":true`, bounding box max `[64,34,44]`, `files` containing `bracket.stl`, and top-level `metrics`. Highlight the changed X size (`64`). | "Same kernel over MCP. Your agent gets structured JSON, not screenshots." |
| **0:38.0–0:42.0** | Montage | Three 1.2 s cuts in the viewer: `out/dice.stl` (slow spin), `out/vase.stl` (slow spin, show fluted lobes), `out/enclosure.stl` (tilt to show open top, port, button hole and floor slots). Small chips: `D6 dice · ≈ 7.8 cm³`, `faceted vase · ≈ 103.6 cm³`, `vented enclosure · ≈ 35.8 cm³`. | "Dice. Vase. Enclosure with cutouts." |
| **0:42.0–0:45.0** | End card | `assets/banner.svg` layout (dark, amber wireframe cube, wordmark). Beneath it, one line of mono text: `MIT · pure Rust · zero crates · CLI + MCP · STL/OBJ`. Hold 3 s; fade to black at 45.0. | "millmesh — A 1 MB CAD kernel for your agent." |

**Total: 45.0 s.** If a terminal command takes longer than planned on your
machine, trim the `cat` beat first, then shorten the montage to two STLs; never
trim the watertight metrics beat.

---

## Terminal choreography (copy-paste ready)

```bash
# Pre-roll (from repo root): build and stage the demo folder.
# Copy the five complete scenes from docs/SHOWCASE.md into demo/ as:
#   bracket.mm  stand.mm  dice.mm  vase.mm  enclosure.mm
cargo build --release
mkdir -p demo && cd demo
# Make millmesh runnable by name for the take:
export PATH="$PWD/../target/release:$PATH"     # macOS/Linux
# Windows (PowerShell): $env:Path = "$PWD\..\target\release;$env:Path"

# 0:02.5 — the binary (PowerShell: Get-Item ..\target\release\millmesh.exe | Select Length)
ls -lh ../target/release/millmesh
clear

# 0:05.0 — the scene
cat bracket.mm
clear

# 0:10.5 — build + measure + export (creates out/ automatically)
millmesh run bracket.mm --out out

# 0:22.5 — second part
millmesh run stand.mm --out out

# 0:32.5 — MCP server (starts silently; keep it running for the agent host)
millmesh mcp
```

The five SHOWCASE scenes in `demo/` are the exact files to record:
`bracket.mm`, `stand.mm`, `dice.mm`, `vase.mm`, and `enclosure.mm`. Running
each with `millmesh run <name>.mm --out out` writes `<name>.stl` into `out/`
and prints the compact metrics JSON plus the `exported ...` line.

Notes for the editor:

- **Do not fake JSON.** `print(part)` prints one compact JSON line; `run` then
  prints one `exported <path> (<format>, <bytes> bytes)` line per file. If your
  printed volume differs in the last digits from the chips above (platform
  floating-point or a newer build), use the live printed value or keep the chip
  as approximate with `≈`. Never put a number on screen that the terminal in
  the same take did not print.
- **MCP is silent at startup by design.** Do not wait for a "server ready"
  banner; `millmesh mcp` prints nothing until a JSON-RPC request arrives, and
  stdout must stay protocol-only. Start it, hold briefly on the blank cursor,
  then switch windows. If you show the raw exchange instead of an agent host,
  paste a single-line `initialize` request followed by a `tools/call` for
  `model_dsl` and let the one-line JSON-RPC response be the visual.
- **Speed ramp, don't jump-cut:** typing can be sped up 2–3× between 0:05 and
  0:10, but let Enter and the JSON output play at 1× so the result reads as
  instant.
- **Cursor:** enlarge to 1.3× or add a subtle amber click ring on Enter.
- **Zoom punch-ins:** scale 1.15× over 6 frames, hold, scale back. Use for
  `"watertight":true` in both runs and the changed bbox in the MCP beat.

---

## Optional voiceover (≈ 45 s at a relaxed pace, ~95 words)

> Your agent can write code, but it can't open Blender. This is millmesh — a
> tiny CAD kernel in pure Rust, under two megabytes, zero third-party crates.
> Describe a part in a small `.mm` file: boxes, cylinders, wedges, extrusions,
> booleans. Run it. Get back compact JSON — watertight, volume, bounding box —
> and a printable STL in millimetres. A bracket. A phone stand. Dice. A faceted
> vase. An enclosure with cutouts. Same kernel over MCP, structured JSON for
> your agent. MIT licensed. millmesh: a tiny CAD kernel for your agent.

**Delivery:** calm and matter-of-fact, not hyped. Land "watertight: true" and
"zero crates" clearly. Use the binary size shown on screen if you quote a
number; if your measured binary is larger than 2 MB on your platform, say "a
small CAD kernel" instead of "a tiny" with any specific number — the caption
and voiceover must never claim a size the take did not show.

---

## Optional music and pacing

- Soft minimal tech pulse, ~100 BPM, no vocals; cut to silence for the last
  0.7 s of the end card.
- Duck music by 6 dB under the JSON print at 0:11–0:16 and 0:23–0:27 so the
  "watertight" beat lands.
- No whooshes on every cut — at most one soft riser into the MCP beat and one
  into the end card.

---

## Vertical / short cutdown (15 s, same footage)

1. **0:00–0:03:** cold open title + `ls -lh` binary size.
2. **0:03–0:08:** `millmesh run bracket.mm --out out` → JSON → `out/bracket.stl` orbit.
3. **0:08–0:11:** `millmesh run stand.mm --out out` → `out/stand.stl` orbit.
4. **0:11–0:13:** MCP `model_dsl` tool call returning `"watertight":true` and bbox `[64,34,44]`.
5. **0:13–0:15:** end card with banner + tagline.

Crop the terminal to its command lines for 9:16; keep captions above the
bottom 15% safe zone.

---

## Asset and license notes for the edit

- Use `assets/banner.svg` and `assets/social-preview.svg` unmodified for cards;
  render them at 1280×320 and 1280×640 and scale down in a 1920×1080 comp.
- Captions and voiceover text in this document are original and MIT-licensed
  with the repository.
- If you publish the recording, describe the result honestly: "STL exported in
  millimetres; watertight flag from millmesh's own check; inspect in your
  slicer before printing." Do not claim slicer or printer validation that the
  video did not show.

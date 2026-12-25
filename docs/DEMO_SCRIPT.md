# millmesh — 45-Second Demo Recording Script

**Working title:** *A 1 MB CAD kernel for your agent.*
**Length:** 45.0 seconds · **Format:** 1920×1080, 30 or 60 fps, H.264/MP4 ·
**Audio:** optional soft music bed + optional voiceover (both scripts below).
**Audience:** developers who run coding agents and want real 3D output without
installing a desktop CAD stack.

> **Before you record:** The terminal commands and `.mm` snippets below use the
> canonical surface (`millmesh run scene.mm`, `print(...)`, `export(...)`).
> Confirm the exact CLI verb and any flags against the repository README and
> `millmesh --help` first, and adjust the keystrokes to match. Every number
> shown on screen must come from the live run — the volumes quoted in the shot
> list are the approximate values from [SHOWCASE.md](SHOWCASE.md), not a
> promise of exact digits.

---

## One-line concept

A terminal and an STL viewer, side by side. In 45 seconds an agent writes plain
text, runs one tiny binary, and produces measured, watertight, printable parts
— then does it again over MCP.

---

## Pre-roll checklist (do this before recording)

- [ ] `cargo build --release` has finished. You will record `ls -lh
      target/release/millmesh` (macOS/Linux) or `Get-Item
      target\release\millmesh.exe | Select Length` (Windows) once, live, so the
      size on screen is the measured size of this build. Use that real number
      in the caption ("N MB, zero crates"); do not hardcode a byte count.
- [ ] Create a clean `demo/` folder containing two files copied from
      [SHOWCASE.md](SHOWCASE.md): `bracket.mm` (section 1) and `stand.mm`
      (section 2). Optionally also `dice.mm`, `vase.mm`, and `enclosure.mm`
      for the montage, built ahead of time.
- [ ] Pre-build all STLs once to warm up and confirm each prints
      `"watertight": true`. Delete the STL files afterwards so the recording
      shows them being created.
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
never over terminal output that matters. Use the existing
`assets/banner.svg` and `assets/social-preview.svg` for cards.

---

## Shot list (45.0 s)

| Time | Shot | On screen | Caption (burned in) |
|---|---|---|---|
| **0:00.0–0:02.5** | Cold open | Terminal already open, cursor blinking on an empty prompt. Cut or fade in title overlay over the dark terminal: **millmesh** wordmark + amber cube icon, tagline "A 1 MB CAD kernel for your agent." | *(title card carries the tagline)* |
| **0:02.5–0:07.0** | The binary | Type `ls -lh target/release/millmesh` (or PowerShell equivalent). The real size appears. Hold 2 s. `clear`. | "One pure-Rust binary. Zero crates. Standard library only." |
| **0:07.0–0:11.5** | The scene | `cat bracket.mm` with a tiny syntax highlight treatment (or `less` with colour). Frame the top parameter block (`w = 60`, `t = 6`, `hole_r = 2.3`) and the final line `part = body.difference(bh1)...`. If `cat` is too long for 4.5 s, show `head -n 14 bracket.mm` and cut to the build. | "A part is a plain-text `.mm` scene: variables, primitives, booleans." |
| **0:11.5–0:16.5** | Build + measure | Type `millmesh run bracket.mm` and press Enter. JSON metrics print. Punch in / zoom toward `"watertight": true`, `"volume"` (≈ 24,612 mm³), and `"bounding_box"` size `[60, 34, 44]`. Highlight the line `bracket.stl` written. | "Build → CSG → measure, in milliseconds. Watertight: true." |
| **0:16.5–0:22.5** | The bracket | Cut to the viewer pane (or full-screen viewer for 2 s): `bracket.stl` fresh off the export. Orbit slowly 30–40° so the upright, the four M4 holes, and the base are all readable. Chips fade in: `bracket.stl` · `binary STL` · `watertight: true` · `≈ 24.6 cm³`. | "An L-bracket with four real holes — printed straight from the STL." |
| **0:22.5–0:27.0** | Second part | Back to terminal: type `millmesh run stand.mm`. Metrics print; highlight `"watertight": true` and the volume (≈ 263,304 mm³). | "Different part, same three seconds: an extruded phone stand." |
| **0:27.0–0:32.5** | The stand | Cut to viewer: `stand.stl`. Orbit to show the side profile — the 40° cradle, the raised lip, and the cable notch at front center. Slow push-in on the lip. Chips: `stand.stl` · `extrude + 1 cut` · `≈ 263 cm³`. | "Extrude a profile. Cut a notch. Done." |
| **0:32.5–0:38.0** | The agent loop | Split terminal or second window: start `millmesh mcp` (hold 0.8 s on the server-ready line). Switch to the agent host (Claude Code, Codex, OpenCode, or any MCP client) and show a real tool call: *"Make the bracket 4 mm wider and measure it."* The tool response returns JSON — `"watertight": true` and a bounding box whose X size is now `64`. Highlight the changed numbers. | "Same kernel over MCP. Your agent gets structured JSON, not screenshots." |
| **0:38.0–0:42.0** | Montage | Three 1.2 s cuts in the viewer: `dice.stl` (slow spin), `vase.stl` (slow spin, show fluted lobes), `enclosure.stl` (tilt to show open top and port cutouts). Small chips: `D6 dice · ≈ 7.1 cm³`, `extruded vase · ≈ 103.6 cm³`, `vented enclosure · ≈ 35.8 cm³`. | "Dice. Vase. Enclosure with cutouts." |
| **0:42.0–0:45.0** | End card | `assets/banner.svg` layout (dark, amber wireframe cube, wordmark). Beneath it, one line of mono text: `MIT · pure Rust · zero crates · CLI + MCP · STL/OBJ`. Hold 3 s; fade to black at 45.0. | "millmesh — A 1 MB CAD kernel for your agent." |

**Total: 45.0 s.** If a terminal command takes longer than planned on your
machine, trim the `cat` beat (0:07–0:11.5) first, then the montage to two
STLs; never trim the watertight metrics beat.

---

## Terminal choreography (copy-paste ready)

```bash
# 0:02.5 — the binary (use PowerShell equivalent on Windows)
ls -lh target/release/millmesh
clear

# 0:07 — the scene
cat bracket.mm
clear

# 0:11.5 — build + measure + export
millmesh run bracket.mm

# 0:22.5 — second part
millmesh run stand.mm

# 0:32.5 — MCP server (second terminal or background)
millmesh mcp
```

Notes for the editor:

- **Do not fake JSON.** If the printed volume differs from the approximate
  number in the chip (tessellation and BSP splits change the last digits, and
  triangle counts are not predicted), show the chip as approximate with `≈` or
  use the actual printed value. Never put a number on screen that the terminal
  in the same take did not print.
- **Speed ramp, don't jump-cut:** typing can be sped up 2–3× between 0:07 and
  0:11, but let Enter and the JSON output play at 1× so the result reads as
  instant.
- **Cursor:** enlarge to 1.3× or add a subtle amber click ring on Enter.
- **Zoom punch-ins:** scale 1.15× over 6 frames, hold, scale back. Use for
  `"watertight": true` in both runs and the changed bbox in the MCP beat.

---

## Optional voiceover (≈ 45 s at a relaxed pace, ~92 words)

> Your agent can write code, but it can't open Blender. This is millmesh — a
> one-megabyte CAD kernel in pure Rust. Describe a part in a tiny `.mm` file:
> boxes, cylinders, extrudes, booleans. Run it. Get back watertight, volume,
> bounding box — and a printable STL in millimetres. A bracket. A phone stand.
> Dice. A vase. An enclosure with cutouts. Same kernel over MCP, structured
> JSON for your agent. No crates. MIT licensed. millmesh: a one-megabyte CAD
> kernel for your agent.

**Delivery:** calm and matter-of-fact, not hyped. Land "watertight: true" and
"zero crates" clearly. If the measured binary is larger than 2 MB on your
platform, say "a tiny CAD kernel" instead of "one-megabyte" — the caption and
voiceover must never claim a size the take did not show.

---

## Optional music and pacing

- Soft minimal tech pulse, ~100 BPM, no vocals; cut to silence for the last
  0.7 s of the end card.
- Duck music by 6 dB under the JSON print at 0:12–0:16 and 0:23–0:27 so the
  "watertight" beat lands.
- No whooshes on every cut — at most one soft riser into the MCP beat and one
  into the end card.

---

## Vertical / short cutdown (15 s, same footage)

1. **0:00–0:03:** cold open title + `ls -lh` binary size.
2. **0:03–0:08:** `millmesh run bracket.mm` → JSON → `bracket.stl` orbit.
3. **0:08–0:11:** `millmesh run stand.mm` → `stand.stl` orbit.
4. **0:11–0:13:** MCP tool call returning `"watertight": true`.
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

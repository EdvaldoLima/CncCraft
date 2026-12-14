# CncCraft

### [Website &amp; documentation → freegroup.github.io/CncCraft](https://freegroup.github.io/CncCraft/)

**From idea to chips in minutes.** CncCraft is free, open-source CNC design software for makers: draw your part, add toolpaths, watch it mill in 3D, and export the G-Code for your machine — all in one fast, native app for macOS, Linux and Windows.

> **Clean-room implementation.** CncCraft is an independent reimplementation built from scratch by observing the *behaviour* of the original software. **No source code was taken from Vectric Spark, and the original application was never decompiled, disassembled, or reverse-engineered.** Every line of code here is original work. CncCraft is not affiliated with, endorsed by, or connected to Vectric Ltd. "Vectric" and "Spark" are trademarks of their respective owners.

<table>
<tr>
<td><img src="docs/assets/img/oberflaeche.png" alt="2D design canvas" width="480"/></td>
<td><img src="docs/assets/img/ansicht-3d.png" alt="3D milling simulation" width="480"/></td>
</tr>
</table>

## Why CncCraft

- **Design and machine in one place.** No juggling between a CAD tool, a CAM tool and a G-Code viewer.
- **See it before you cut it.** A real-time 3D simulation mills the material with the actual cutter, so mistakes show up on screen, not on your workpiece.
- **Parametric when you need it.** Type `Board_W - 2*Margin` into any size field and the whole design follows when a variable changes.
- **Shapes from code.** Plugins draw parts from a few values — a gear from its teeth, a box with finger joints from its inner size — and redraw when a value changes. Browse the [plugin gallery](https://freegroup.github.io/CncCraft/hilfe/Help/page/plugin-galerie/index.html) and try them in the browser.
- **Fits your workflow.** Import and export DXF and SVG, and generate G-Code for GRBL or your own post-processor.
- **Free, forever.** MIT-licensed, no account, no subscription, no cloud.

## Features

| | |
|---|---|
| **Draw** | Lines and polylines, Bézier splines, rectangles, circles, arcs, ellipses, polygons, slots, TrueType text, DXF and SVG import, images as templates |
| **Edit** | Node editing, move / scale / rotate / mirror, offset, union / subtract / intersect, trim and join, rounded and chamfered corners, blends, align, groups, construction lines, snapping, layers |
| **Patterns** | Rectangular and circular patterns whose counts and distances take formulas |
| **Parametric** | Named variables, formulas in every size field, distances, horizontal / vertical, point-on-line, tangent and fix constraints, text poured into an outline |
| **Plugins** | Parametric shapes from small JavaScript files, with a gallery, a browser playground and a guide for AI assistants |
| **Toolpaths** | Profile and cut-out, pocket, V-carving, drilling and slots, with a tool library, materials and machining-time estimates |
| **Simulation** | Real-time 3D milling preview (1/60× to 60×) with the cutter shown in place |
| **Capture** | Trace an object's outline with the camera on a printed calibration sheet |
| **Output** | G-Code for GRBL and custom post-processors, DXF (R12 / R14) and SVG export |
| **Comfort** | Undo / redo, light and dark theme, English, German, Brazilian Portuguese and Chinese, automation from the script window |

## Plugins & gallery

[![Plugins from the CncCraft gallery: a spur gear, a box with finger joints, a snowflake, Raspberry Pi mounting holes, a clock face, a honeycomb area, a bolt circle and a rose](docs/assets/img/plugin-galerie.png)](https://freegroup.github.io/CncCraft/hilfe/Help/page/plugin-galerie/index.html)

A plugin is one small JavaScript file that draws a shape from a few values. In CncCraft it becomes a tool in the palette: place it, change its values under *Properties*, and the shape — and every toolpath on it — follows.

- **[Plugin gallery](https://freegroup.github.io/CncCraft/hilfe/Help/page/plugin-galerie/index.html)** — gears, boxes, hole patterns for a Raspberry Pi or an Arduino, clock faces and more, each drawn live with the same runtime as the app.
- **[Playground](https://freegroup.github.io/CncCraft/playground/index.html)** — edit a plugin in the browser with a live preview and a console, then download it for your plugin folder.
- **[agent.md](https://freegroup.github.io/CncCraft/assets/plugins/agent.md)** — a guide for AI assistants such as Claude or ChatGPT: paste it into the chat, describe your part, and get a plugin back.
- **[How plugins work](https://freegroup.github.io/CncCraft/hilfe/Help/page/plugins/index.html)** and **[every command](https://freegroup.github.io/CncCraft/hilfe/Help/page/plugin-befehle/index.html)**.

## Download

Get the latest version for your platform from the [**Releases page**](https://github.com/freegroup/CncCraft/releases/latest): macOS (Apple Silicon and Intel), Linux (`.tar.gz` / `.deb`) and Windows (installer).

## Build from source

Requires [Rust](https://rustup.rs) (stable):

```bash
cargo run --release
```

Releases are automated with [semantic-release](https://semantic-release.gitbook.io/): `fix:` commits cut a patch, `feat:` a minor and `feat!:` a major version. See [BUILD.md](BUILD.md) for packaging details.

---

Crafted with **CraftAnything** — more Craft Apps on the [freegroup GitHub profile](https://github.com/freegroup). Licensed under [MIT](LICENSE).

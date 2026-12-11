# CncCraft agent guide (skill)

CncCraft is a CNC/CAD editor: you draw shapes on a material board, attach milling
operations (toolpaths) to them, preview the cut in 3D and export G-code. It can be **driven by a script
for demo recordings**: the script drives the program the way a person would,
with a visible virtual mouse. Every move, click and key press is shown on screen (a large mouse in the
bottom-right corner shows the pressed button, keys appear as keycaps), so the result can be recorded
as a tutorial or TikTok-style video. Captions can be faded in: a standing `text_title` and a changing `text_subtitle`.

Use this guide to write scripts. Play them in CncCraft's script window (Help → Automation…, then Play).

## Script syntax

- One command per line: `command name=value name=value …`.
- Values: numbers (`120`, `2.5`), words (`Plywood`, `vertical`), quoted text (`"Hello world"`),
  lists (`[1, 2, 3]`), `true` / `false`.
- `# …` or `// …` starts a comment (also at the end of a line). Blank lines are ignored.
- `name = command …` keeps the command's result under `name`. A later line uses it as `$name` (the
  whole result) or `$name.field`, e.g. `$c.id` — also inside lists: `shape_ids=[$c.id, $r.id]`.
- Drawing commands return `{"id": N}`: keep it (`c = draw_circle …`) to cut, move or delete the shape later.
- A line that fails stops the script, and the log says why.

## Coordinates and units

- Shapes, guides and toolpaths are placed on the board: x from the left edge, y from the
  **bottom** edge (y grows upwards). The board is `width` × `height` from `new_job`.
- Every length – numbers, formulas and variables – is written in **the document's unit**: mm, or
  inches in an inch document (`new_job unit=in`). The answers of `state`, `guides_list` and
  `list_tools` are in it too. A document's unit is chosen when it is made and stays fixed.
- The pointer commands (`move_to`, `click`, `drag`, `long_press`, `double_click`) use **screen pixels**
  from the window's top-left; prefer the board-level commands (`drag_shape`, `guide_move`, …), which
  find the right screen place themselves.

## How a script runs

- Each line waits until the visible mouse has finished the previous one, so nothing happens faster
  than a viewer can follow. A change happens only once the mouse has arrived (it moves to a guide's
  handle, then the guide moves).
- `wait time=N` holds the scene for N seconds (`seconds=N` is the older name); `replay_speed speed=N`
  (0.25–4) makes the mouse slower or faster.
- For a recording with a spoken commentary: `teleprompt text="…"` shows the presenter what to say,
  large, in the teleprompter (the script window turns into it while the script plays; it is a window
  of its own and is not recorded), with the coming lines faint underneath. It is an implicit wait: the
  FIRST `teleprompt` shows at once, every later one holds the script on the line still showing until the
  presenter clicks "Weiter", then shows the next — so they read a line, press Weiter, read the next.
  `wait key=space` (or `enter`, `maus_left`, `maus_right`, `button` for a "Weiter" button) holds the
  script until the presenter gives that input, however long they talk; the key or click does nothing
  else. While the script waits like this, the presenter may use the program themselves (draw,
  click, type) — it is recorded, and the virtual mouse follows their mouse and shows their keys;
  once they give the awaited input the script takes over again, and from then on their own mouse
  and keys are held back until the next wait. When the script starts, the main window and the
  teleprompter are put side by side.
- `avatar show=bottom_right` (or `bottom_left`, `top_left`, `top_right`; `camera=1` for another camera)
  shows the presenter's camera picture, round and mirrored, in that corner over everything (the mouse
  too) — so it is in the recording; calling it again moves it without stopping the camera. `avatar hide` takes it away
  (the recording goes on). A bare word in a line is a switch that is on: `avatar hide` = `avatar hide=true`.
  Showing the avatar also turns on the microphone: a recording made while the avatar is up carries that
  sound (the presenter's voice-over), lip-synced to the picture — so `avatar show=…` before
  `recording_start` to get sound. With no avatar the video is silent.
- `text_subtitle` (and `text_title`) do not wait: show the caption, then do the thing it describes.
- Things must be on screen to be clicked: if a shape is outside the view, run
  `view_fit` first. `view mode=3d` shows the board in 3D; the cuts appear after `toolpath_preview`
  (the mouse opens the toolpaths panel on the right and clicks Preview).
- `dimension` sets a distance between two shapes (or a shape and the `plate`) with the mouse, as the
  "D" tool does: `shape1` is the reference, `shape2` moves until the distance holds and keeps it
  when `shape1` is moved later. The ends are named sides (`left`, `right`, `top`, `bottom`), the
  `center`, corners (`bottom_left` …) or a vector's `node<N>` / `segment<N>`; the `plate` offers
  its four sides only (`left`, `right`, `top`, `bottom`).
- The toolbar's switches are set with `decoration name=origin|grid|dimensions|rulers` and
  `snap name=geometry|center|gap` (`on=false` turns one off): the mouse clicks the button, and only
  when it is not already as asked — so a script can make sure the dimensions show before a recording.
- Locked construction lines (`guides_lock_all`) cannot be added, moved or deleted until
  `guides_unlock_all`.
- Read the current situation with `state` (shapes, toolpaths, selection), `guides_list` and `window`
  (window size, panels, view, replay speed, whether the mouse is still busy).

## Commands

Every line of a script is one of these commands. Parameters are `name=value`; required ones are marked. *Returns* is what a later line can use through a variable.

### `agent_md`

Get the agent guide (Markdown): what CncCraft and its script language are for, the syntax, coordinates and pacing rules, every command with its parameters and return value, and example scripts. Read it first to write scripts.

No parameters.

*Returns:* Text: the agent guide as Markdown.

```
agent_md
```

### `state`

Report the current job (size, material), the shapes (id, kind, centre, size in the document's unit) and the toolpaths (index, name, tool, depth). Use it to find shape ids before adding toolpaths.

No parameters.

*Returns:* JSON {"job": {"width", "height", "thickness", "material"}, "selection": [ids], "shapes": [{"id", "kind", "cx", "cy", "width", "height"}], "toolpaths": [{"index", "name", "tool", "cut_depth"}]}.

```
state
```

### `list_materials`

List the material keys available for a job (e.g. for new_job).

No parameters.

*Returns:* JSON {"materials": [keys]}.

```
list_materials
```

### `list_tools`

List the cutters available for the current job's material (name, kind, diameter in the document's unit).

No parameters.

*Returns:* JSON {"material", "tools": [{"name", "kind", "diameter"}]}.

```
list_tools
```

### `list_fonts`

List the fonts a text can be set in: the built-in font and every installed font family with its styles (regular, bold, italic …). `search` keeps the families whose name contains it.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `search` | string | no |  | Only families whose name contains this (any case). |

*Returns:* JSON {"built_in", "families": [{"family", "styles": [{"font", "style", "weight", "italic"}]}]}.

```
list_fonts
```

### `window`

Report the window size, whether the cursor is still playing (busy), which side panels are open, the view (2d or 3d), the replay speed and the recording. With width and/or height (logical points), it resizes the window first — set a steady size before recording_start. With format it sets the window to the shape a platform prefers and a following recording_start records at that platform's size (a screen too small for it gives a smaller video of the same shape).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `format` | string | no | youtube \| 4k \| tiktok \| insta \| pinterest | Set the window to a platform's video format (instead of width/height): youtube = YouTube: 16:9, 1920 × 1080 (Full HD); 4k = 4K: 16:9, 3840 × 2160 (YouTube's top size); tiktok = TikTok, Reels, Shorts: 9:16 upright, 1080 × 1920; insta = Instagram feed: 4:5 upright, 1080 × 1350; pinterest = Pinterest: 2:3 upright, 1000 × 1500. |
| `height` | number | no |  | New window height in points (optional; keeps the current height if left out). |
| `width` | number | no |  | New window width in points (optional; keeps the current width if left out). |

*Returns:* JSON {"width", "height" (the size asked for, in points), "video": {"format", "width", "height"} or null (the size a recording will have), "busy", "panels": {"tools", "milling"}, "view", "replay_speed", "recording": path or null}.

```
window
```

### `new_job`

Start a new job with a size, thickness and material key (e.g. Softwood, Hardwood, Plywood, MDF, Acrylic, Aluminium), in mm or, with unit=in, in inches; the unit stays fixed for the document.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `width` | number | yes |  | Width of the material (x), in the job's unit (default 300 mm). |
| `height` | number | yes |  | Height of the material (y), in the job's unit (default 200 mm). |
| `material` | string | no |  | Material key from list_materials, e.g. Plywood or MDF. |
| `thickness` | number | no |  | Material thickness, in the job's unit (default 18 mm). |
| `unit` | string | no | mm \| in | The unit of the document: every length is written in it (default mm). |

*Returns:* Text "new job".

```
new_job width=10 height=10
```

### `draw_rectangle`

Add a rectangle by its centre (cx, cy) and width/height (in the document's unit); optional corner_radius (in the document's unit). Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `cx` | number | yes |  | Centre x in the document's unit (from the left edge of the material). |
| `cy` | number | yes |  | Centre y in the document's unit (from the bottom edge of the material). |
| `width` | number | yes |  | Width in the document's unit. |
| `height` | number | yes |  | Height in the document's unit. |
| `corner_radius` | number | no |  | Rounded corners: their radius in the document's unit (default 0, sharp). |

*Returns:* JSON {"id": N} — the new rectangle's shape id.

```
draw_rectangle cx=10 cy=10 width=10 height=10
```

### `draw_circle`

Add a circle by centre (cx, cy) and radius (in the document's unit). Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `cx` | number | yes |  | Centre x in the document's unit (from the left edge of the material). |
| `cy` | number | yes |  | Centre y in the document's unit (from the bottom edge of the material). |
| `radius` | number | yes |  | Radius in the document's unit. |

*Returns:* JSON {"id": N} — the new circle's shape id.

```
draw_circle cx=10 cy=10 radius=10
```

### `draw_ellipse`

Add an ellipse by centre (cx, cy) and full width/height (in the document's unit). Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `cx` | number | yes |  | Centre x in the document's unit (from the left edge of the material). |
| `cy` | number | yes |  | Centre y in the document's unit (from the bottom edge of the material). |
| `width` | number | yes |  | Full width in the document's unit. |
| `height` | number | yes |  | Full height in the document's unit. |

*Returns:* JSON {"id": N} — the new ellipse's shape id.

```
draw_ellipse cx=10 cy=10 width=10 height=10
```

### `draw_polygon`

Add a regular polygon by centre (cx, cy), radius (in the document's unit) and number of sides (>=3). Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `cx` | number | yes |  | Centre x in the document's unit (from the left edge of the material). |
| `cy` | number | yes |  | Centre y in the document's unit (from the bottom edge of the material). |
| `radius` | number | yes |  | Distance from the centre to a corner, in the document's unit. |
| `sides` | number | yes |  | Number of sides (3 or more). |

*Returns:* JSON {"id": N} — the new polygon's shape id.

```
draw_polygon cx=10 cy=10 radius=10 sides=10
```

### `add_text`

Add text by centre (cx, cy), the text and the letter height (default 20 mm), optionally in an installed font (see list_fonts) and bold/italic. Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `cx` | number | yes |  | Centre x in the document's unit (from the left edge of the material). |
| `cy` | number | yes |  | Centre y in the document's unit (from the bottom edge of the material). |
| `text` | string | yes |  | The text to write. |
| `bold` | boolean | no |  | Bold, if the font's family has a bold style (default false). |
| `font` | string | no |  | A font family ("Arial") or full font name ("Arial Bold") from list_fonts; default: the built-in font. |
| `height` | number | no |  | Letter height in the document's unit (default 20). |
| `italic` | boolean | no |  | Italic, if the font's family has an italic style (default false). |

*Returns:* JSON {"id": N} — the new text's shape id.

```
add_text cx=10 cy=10 text="text"
```

### `drag_shape`

Drag a shape with the visible mouse: the cursor goes to the shape, presses, glides and releases so the top-left corner of the shape's outline box lands at (left, top). It is the app's own drag, so the shape snaps to the grid and to construction lines (and attaches to a line it lands on), as by hand. Returns {"id", "from", "to"}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `id` | string | yes |  | The shape's id (from a drawing tool's result or the state tool). |
| `left` | number | yes |  | Where the left edge of the shape should end up, in the document's unit from the left edge of the material. |
| `top` | number | yes |  | Where the top edge of the shape should end up, in the document's unit from the bottom edge of the material. |

*Returns:* JSON {"id", "from": {"left", "top"}, "to": {"left", "top"}} — the place asked for; the shape may snap a little to the grid or a construction line (read it back with state).

```
drag_shape id=$s.id left=10 top=10
```

### `delete_shapes`

Delete shapes by their ids. Returns {"deleted": [...]}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `ids` | array | yes |  | The ids of the shapes to delete. |

*Returns:* JSON {"deleted": [ids]}.

```
delete_shapes ids=[$s.id]
```

### `select`

Select shapes by their ids (clears the previous selection). Returns {"selected": [...]}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `ids` | array | yes |  | The ids of the shapes to select. |

*Returns:* JSON {"selected": [ids]}.

```
select ids=[$s.id]
```

### `set_variable`

Create or change a document variable: a name and an expression (a number or formula). Shapes and toolpaths bound to it follow.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `name` | string | yes |  | The variable's name, e.g. plate_w: a letter first, then only a-z, A-Z, 0-9 and _. |
| `expression` | string | yes |  | A number or formula, e.g. 120 or plate_w/2. |

*Returns:* Text "NAME = EXPRESSION".

```
set_variable name="text" expression="text"
```

### `dimension`

Set a distance constraint (a "D" dimension) between two shapes, the way a person does it, with the visible mouse: press D, click location1 on shape1, click location2 on shape2, click beside them to place the dimension, type the value into the field that opens, Enter, and D to leave the mode. shape1 is the reference; shape2 is the one that moves until the distance holds (and keeps it from then on). A shape is its id, or plate for the material plate — the plate never moves, so it is always the reference. Two lines must be parallel; between a point and a line, or two lines, the distance is measured across the line. Both ends must be visible (else view_fit first). Returns {"from", "to", "axis", "value"}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `shape1` | string | yes |  | The reference shape: its id (from a drawing tool's result or the state tool), or plate. |
| `location1` | string | yes |  | Where on shape1 the dimension hangs: a side (left, right, top, bottom — lines), the center, a corner (bottom_left, bottom_right, top_right, top_left), or on a vector node<N> / segment<N> (counted from 1). The sides and corners are those of the shape's outline box. One of: left, right, top, bottom, center, bottom_left, bottom_right, top_right, top_left, node<N>, segment<N>. |
| `shape2` | string | yes |  | The shape that moves: its id, or plate (then the two ends swap — the plate never moves). |
| `location2` | string | yes |  | Where on shape2 the dimension hangs: a side (left, right, top, bottom — lines), the center, a corner (bottom_left, bottom_right, top_right, top_left), or on a vector node<N> / segment<N> (counted from 1). The sides and corners are those of the shape's outline box. One of: left, right, top, bottom, center, bottom_left, bottom_right, top_right, top_left, node<N>, segment<N>. |
| `axis` | string | no | horizontal \| vertical \| aligned | Only between two points: measure across (horizontal), up (vertical) or straight (aligned). Default: the way the two points lie farther apart. |
| `value` | string | no |  | The distance in the document's unit: a number, or a formula or variable (e.g. 20, rand*2). Without it the distance is kept as it is now. |

*Returns:* JSON {"from": {"shape", "location"}, "to": {"shape", "location"}, "axis", "value"} — the reference end, the end whose shape moves, how it is measured and the value set (the current distance when no value was given).

```
dimension shape1="text" location1="text" shape2="text" location2="text"
```

### `add_toolpath`

Create a milling toolpath, all through the UI: the visible mouse clicks the shapes to select them (Shift for the extra ones), opens the milling panel if needed, clicks the operation's button, types the depths into the editor's fields when given, and clicks Anwenden. Fields left out keep the material's standard value. All shapes must be on screen (run view_fit first if needed).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `kind` | string | yes | profile \| cutout \| pocket \| slot \| drill \| vcarve | The milling operation: profile (along the outline), cutout (cut the part free), pocket (clear the inside), slot, drill (holes) or vcarve. |
| `shape_ids` | array | yes |  | The ids of the shapes to cut (from a drawing tool's result or the state tool). |
| `cut_depth` | string | no |  | How deep the cut goes in total (the 'Zieltiefe' field): a number in the document's unit or a variable/formula like platte_d or platte_d/2 (optional). |
| `max_depth_per_pass` | string | no |  | The most the cutter takes per pass (the 'Zustellung' field, 'Bohrtiefe je Hub' for drilling): a number in the document's unit or a formula (optional). |

*Returns:* JSON {"kind", "shape_ids": [ids], "cut_depth", "max_depth_per_pass"} — the toolpath is computed once the mouse has clicked Anwenden; read it back with state.

```
add_toolpath kind=profile shape_ids=[$s.id]
```

### `delete_toolpath`

Delete a toolpath by its index in the list (0-based).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `index` | number | yes |  | Position of the toolpath in the list, starting at 0 (see the state tool). |

*Returns:* Text "deleted NAME".

```
delete_toolpath index=10
```

### `guides_list`

List the construction lines (ruler guides): id, axis (vertical = an X value, horizontal = a Y value), offset in the document's unit, formula and attached shape ids, plus whether the lines are locked and the rulers shown.

No parameters.

*Returns:* JSON {"rulers_shown", "locked", "guides": [{"id", "axis", "offset", "expr", "attached": [shape ids]}]}.

```
guides_list
```

### `guide_add`

Add a construction line (ruler guide): axis "vertical" (an X value, measured from the left edge) or "horizontal" (a Y value, from the bottom), at offset (in the document's unit). Turns the rulers on if needed. Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `axis` | string | yes | vertical \| horizontal | vertical: a line at an x value; horizontal: a line at a y value. |
| `offset` | number | yes |  | Distance in the document's unit from the left edge (vertical) or the bottom edge (horizontal). |

*Returns:* JSON {"id": GUID} — the new construction line's id.

```
guide_add axis=vertical offset=10
```

### `guide_move`

Move a construction line (from guides_list) to a new distance (in the document's unit). The visible mouse drags it on the ruler; any attached shapes follow. Returns {"id": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `id` | string | yes |  | The construction line's id (from guide_add or guides_list): a GUID. |
| `offset` | number | yes |  | The new distance in the document's unit from the left edge (vertical) or the bottom edge (horizontal). |

*Returns:* JSON {"id": GUID}.

```
guide_move id=$s.id offset=10
```

### `guide_delete`

Delete a construction line by its id (from guides_list); its shapes stay put. Returns {"deleted": id}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `id` | string | yes |  | The construction line's id (from guide_add or guides_list): a GUID. |

*Returns:* JSON {"deleted": id}.

```
guide_delete id=$s.id
```

### `guides_delete_all`

Delete every construction line: the mouse glides from one guide's handle to the next and removes each. Shapes stay put. Returns {"deleted": [ids...]}.

No parameters.

*Returns:* JSON {"deleted": [ids]}.

```
guides_delete_all
```

### `guides_lock_all`

Lock every construction line (the mouse clicks the lock in the rulers' corner). Locked lines can't be added, moved, edited or deleted; shapes still snap to them.

No parameters.

*Returns:* Text "locking all construction lines".

```
guides_lock_all
```

### `guides_unlock_all`

Unlock every construction line (the mouse clicks the lock in the rulers' corner), so they can be moved, edited and deleted again.

No parameters.

*Returns:* Text "unlocking all construction lines".

```
guides_unlock_all
```

### `save_project`

Save the project to an absolute .cnccraft path.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `path` | string | yes |  | Absolute path of the .cnccraft project file. |

*Returns:* Text "saved PATH".

```
save_project path=/tmp/out
```

### `export_gcode`

Write the visible toolpaths as a G-code file to an absolute path.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `path` | string | yes |  | Absolute path of the G-code file to write. |

*Returns:* Text saying which file was written.

```
export_gcode path=/tmp/out
```

### `view`

Switch to the 2D or 3D view: the visible mouse clicks the 2D/3D toggle in the canvas bar (nothing is clicked if the view already is the one asked for). Returns {"mode", "changed"}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `mode` | string | yes | 2d \| 3d | 2d: the drawing; 3d: the board in 3D (the cuts show once the preview runs: toolpath_preview). |

*Returns:* JSON {"mode": "2d"|"3d", "changed": true|false}.

```
view mode=2d
```

### `decoration`

Show or hide a decoration of the drawing with the visible mouse, as the "Dekoration" buttons in the toolbar do: origin (the axis cross, in 2D and 3D), grid (shows the grid lines only; snapping to them is `snap name=grid`), dimensions ("Maße anzeigen": the sizes and constraint values), rulers (the rulers at the edge, with the construction lines). The mouse clicks the button only when the switch is not already as asked. Returns {"name", "on", "changed"}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `name` | string | yes | origin \| grid \| dimensions \| rulers | Which decoration: origin, grid, dimensions or rulers. |
| `on` | boolean | no |  | true (default) turns it on, false turns it off. |

*Returns:* JSON {"name", "on", "changed"} — the switch, how it is now, and whether the mouse had to click it.

```
decoration name=origin
```

### `snap`

Turn a snap of the toolbar's "Einrasten" group on or off with the visible mouse: geometry (a shape snaps with its outline box to edges, corners and nodes of others), center (its centre to another's centre), gap (to an equal gap to a neighbour), grid (points to the nearest grid crossing, whether the grid is shown or not). The mouse clicks the button only when the switch is not already as asked. Returns {"name", "on", "changed"}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `name` | string | yes | geometry \| center \| gap \| grid | Which snap: geometry, center, gap or grid. |
| `on` | boolean | no |  | true (default) turns it on, false turns it off. |

*Returns:* JSON {"name", "on", "changed"} — the switch, how it is now, and whether the mouse had to click it.

```
snap name=geometry
```

### `panel_tools_open`

Open the tool column on the left: the visible mouse moves to the panel's fold button (the chevron) and clicks it. Nothing is clicked if it already is open. Returns {"panel", "open", "changed"}.

No parameters.

*Returns:* JSON {"panel": "tools"|"milling", "open": true|false, "changed": true|false}.

```
panel_tools_open
```

### `panel_tools_close`

Close the tool column on the left: the visible mouse moves to the panel's fold button (the chevron) and clicks it. Nothing is clicked if it already is closed. Returns {"panel", "open", "changed"}.

No parameters.

*Returns:* JSON {"panel": "tools"|"milling", "open": true|false, "changed": true|false}.

```
panel_tools_close
```

### `panel_milling_open`

Open the milling (toolpath) panel on the right: the visible mouse moves to the panel's fold button (the chevron) and clicks it. Nothing is clicked if it already is open. Returns {"panel", "open", "changed"}.

No parameters.

*Returns:* JSON {"panel": "tools"|"milling", "open": true|false, "changed": true|false}.

```
panel_milling_open
```

### `panel_milling_close`

Close the milling (toolpath) panel on the right: the visible mouse moves to the panel's fold button (the chevron) and clicks it. Nothing is clicked if it already is closed. Returns {"panel", "open", "changed"}.

No parameters.

*Returns:* JSON {"panel": "tools"|"milling", "open": true|false, "changed": true|false}.

```
panel_milling_close
```

### `script_window`

Open or close the script window (its own OS window for writing and playing a script of commands).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `open` | boolean | no |  | true opens the window, false closes it (default true). |

*Returns:* Text "script window open" or "script window closed".

```
script_window
```

### `screenshot`

Save a PNG of the window to an absolute path (does not close the app).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `path` | string | yes |  | Absolute path of the PNG file to write. |

*Returns:* Text "saving to PATH" (the PNG is written on the next frame).

```
screenshot path=/tmp/out
```

### `file_new`

New job — The mouse opens the File menu and clicks "New job". Keys: ⌘N.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_new
```

### `file_open`

Open… — The mouse opens the File menu and clicks "Open…". Keys: ⌘O.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_open
```

### `file_save`

Save — The mouse opens the File menu and clicks "Save". Keys: ⌘S.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_save
```

### `file_save_as`

Save as… — The mouse opens the File menu and clicks "Save as…". Keys: ⇧⌘S.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_save_as
```

### `file_export_toolpaths`

Save toolpaths… — The mouse opens the File menu and clicks "Save toolpaths…".

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_export_toolpaths
```

### `file_start_page`

Start page — The mouse opens the File menu and clicks "Start page".

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
file_start_page
```

### `edit_undo`

Undo — The mouse opens the Edit menu and clicks "Undo". Keys: ⌘Z.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_undo
```

### `edit_redo`

Redo — The mouse opens the Edit menu and clicks "Redo". Keys: ⇧⌘Z.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_redo
```

### `edit_cut`

Cut — The mouse opens the Edit menu and clicks "Cut". Keys: ⌘X.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_cut
```

### `edit_copy`

Copy — The mouse opens the Edit menu and clicks "Copy". Keys: ⌘C.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_copy
```

### `edit_paste`

Paste — The mouse opens the Edit menu and clicks "Paste". Keys: ⌘V.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_paste
```

### `edit_duplicate`

Duplicate — The mouse opens the Edit menu and clicks "Duplicate". Keys: ⌘D.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_duplicate
```

### `edit_delete`

Delete — The mouse opens the Edit menu and clicks "Delete". Keys: ⌫.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_delete
```

### `edit_group`

Group — The mouse opens the Edit menu and clicks "Group". Keys: ⌘G.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_group
```

### `edit_ungroup`

Ungroup — The mouse opens the Edit menu and clicks "Ungroup". Keys: ⇧⌘G.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_ungroup
```

### `edit_select_all`

Select all — The mouse opens the Edit menu and clicks "Select all". Keys: ⌘A.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_select_all
```

### `edit_node_edit`

Edit nodes — The mouse opens the Edit menu and clicks "Edit nodes". Keys: N.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_node_edit
```

### `edit_job_setup`

Set up workpiece… — The mouse opens the Edit menu and clicks "Set up workpiece…".

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_job_setup
```

### `edit_cancel`

Cancel — The mouse opens the Edit menu and clicks "Cancel". Keys: Esc.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
edit_cancel
```

### `tool_select`

Select — Tools › Select. Keys: S.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_select
```

### `tool_line`

Draw line — Tools › Draw line. Keys: L.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_line
```

### `tool_spline`

Draw spline — Tools › Draw spline. Keys: P.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_spline
```

### `tool_rectangle`

Draw rectangle — Tools › Draw rectangle. Keys: R.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_rectangle
```

### `tool_circle`

Draw circle — Tools › Draw circle. Keys: C.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_circle
```

### `tool_offset`

Offset vectors — Tools › Offset vectors. Keys: O.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_offset
```

### `tool_dimension`

Dimension — Tools › Dimension. Keys: D.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_dimension
```

### `tool_align`

Horizontal/Vertical — Tools › Horizontal/Vertical. Keys: H.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
tool_align
```

### `view_2d`

2D view — The mouse opens the View menu and clicks "2D view". Keys: F2.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
view_2d
```

### `view_3d`

3D view — The mouse opens the View menu and clicks "3D view". Keys: F3.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
view_3d
```

### `view_fit`

Fit view — The mouse opens the View menu and clicks "Fit view". Keys: F4.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
view_fit
```

### `view_toggle_dimensions`

Show dimensions — The mouse opens the View menu and clicks "Show dimensions".

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
view_toggle_dimensions
```

### `toolpath_profile`

Profile — Toolpaths panel › Profile. Opens the Profil toolpath editor for the selected shapes.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_profile
```

### `toolpath_pocket`

Pocket — Toolpaths panel › Pocket. Opens the Tasche (pocket) toolpath editor.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_pocket
```

### `toolpath_drill`

Drilling — Toolpaths panel › Drilling. Opens the Bohren (drill) toolpath editor.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_drill
```

### `toolpath_vcarve`

V-carving — Toolpaths panel › V-carving. Opens the V-Carving toolpath editor.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_vcarve
```

### `toolpath_cutout`

Cutout — Toolpaths panel › Cutout. Opens the Ausschnitt (cutout) toolpath editor.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_cutout
```

### `toolpath_recompute_all`

Recalculate all — Toolpaths panel › Recalculate all.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_recompute_all
```

### `toolpath_preview`

Preview — Toolpaths panel › Preview. The mouse opens the toolpaths panel on the right if needed and clicks Preview: the finished cut in 3D.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_preview
```

### `toolpath_simulate`

Simulate — Toolpaths panel › Simulate. The mouse opens the toolpaths panel on the right if needed and clicks Simulate: the cut animated in 3D.

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_simulate
```

### `toolpath_gcode_motion_on`

Show G-code motion — Toolpaths panel › Show G-code motion. The mouse clicks the "G-code motion in 3D" checkbox so the machine's moves are drawn over the 3D view (does nothing if already on).

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_gcode_motion_on
```

### `toolpath_gcode_motion_off`

Hide G-code motion — Toolpaths panel › Hide G-code motion. The mouse clicks the "G-code motion in 3D" checkbox so the moves are hidden (does nothing if already off).

No parameters.

*Returns:* Text saying what is being done, e.g. "opening Edit › Undo in the menu" (the mouse opens the menu and clicks the item) or "clicking Preview in the toolpaths panel".

```
toolpath_gcode_motion_off
```

### `cursor`

Show or hide the virtual mouse cursor.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `on` | boolean | yes |  | true shows the cursor, false hides it. |

*Returns:* Text "cursor on" or "cursor off".

```
cursor on=true
```

### `move_to`

Glide the cursor to a screen point (pixels from the top-left of the window).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `x` | number | yes |  | Screen x in pixels from the left of the window. |
| `y` | number | yes |  | Screen y in pixels from the top of the window. |

*Returns:* Text "moving"; the cursor glides there.

```
move_to x=10 y=10
```

### `click`

Click at a screen point with the left (default) or right button.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `x` | number | yes |  | Screen x in pixels from the left of the window. |
| `y` | number | yes |  | Screen y in pixels from the top of the window. |
| `button` | string | no | left \| right | Which mouse button (default left). |

*Returns:* Text "clicked"; the click plays on the visible cursor.

```
click x=10 y=10
```

### `double_click`

Double-click at a screen point.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `x` | number | yes |  | Screen x in pixels from the left of the window. |
| `y` | number | yes |  | Screen y in pixels from the top of the window. |

*Returns:* Text "double-clicked"; it plays on the visible cursor.

```
double_click x=10 y=10
```

### `long_press`

Long-press at a screen point (to open a value for editing, like a person holding the mouse).

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `x` | number | yes |  | Screen x in pixels from the left of the window. |
| `y` | number | yes |  | Screen y in pixels from the top of the window. |

*Returns:* Text "long-pressed"; it plays on the visible cursor.

```
long_press x=10 y=10
```

### `drag`

Press at (x1,y1), drag to (x2,y2) and release.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `x1` | number | yes |  | Start x in screen pixels (where the button goes down). |
| `y1` | number | yes |  | Start y in screen pixels. |
| `x2` | number | yes |  | End x in screen pixels (where the button is released). |
| `y2` | number | yes |  | End y in screen pixels. |

*Returns:* Text "dragged"; it plays on the visible cursor.

```
drag x1=10 y1=10 x2=10 y2=10
```

### `type_text`

Type text into the focused field.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `text` | string | yes |  | The text to type into the focused field. |

*Returns:* Text "typed".

```
type_text text="text"
```

### `press_key`

Press a key (Enter, Escape, Tab, Delete, Backspace, Space, arrows, or a single letter/digit) with optional modifiers cmd/shift/alt/ctrl.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `key` | string | yes |  | The key: Enter, Escape, Tab, Delete, Backspace, Space, Up, Down, Left, Right, or a single letter/digit. |
| `alt` | boolean | no |  | Hold Alt/Option. |
| `cmd` | boolean | no |  | Hold ⌘ (Ctrl on Windows/Linux). |
| `ctrl` | boolean | no |  | Hold Ctrl (treated like cmd). |
| `shift` | boolean | no |  | Hold Shift. |

*Returns:* Text "key"; the keys show as keycaps next to the big mouse.

```
press_key key="text"
```

### `wait`

Pause the script. time=<seconds>: a beat for the viewer. key=…: until the presenter presses Enter or Space, clicks the left or right mouse button, or clicks the "Weiter" button the teleprompter shows (key=button) — the teleprompter shows that the script waits, they can go on speaking; a key or click is taken for this only (it does nothing else in the app). "Skript abbrechen" in the teleprompter ends the script at any time. Give either time or key.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `key` | string | no | enter \| space \| maus_left \| maus_right \| button | Wait until the presenter gives this input: enter, space, maus_left (left click), maus_right (right click) or button (a "Weiter" button in the teleprompter). |
| `seconds` | number | no |  | The same as time (the older name). |
| `time` | number | no |  | How long to pause, in seconds (decimals allowed). |

*Returns:* Text "waiting" (for a time) or "waiting for KEY".

```
wait
```

### `teleprompt`

Show the text the presenter is to speak now, large and easy to read, in the teleprompter (while a script plays, the script window turns into it; it is a window of its own, so it is not recorded). It is an implicit wait: the FIRST teleprompt of a run shows at once, but every later one holds the script on the text still showing (the teleprompter shows "Weiter") until the presenter clicks it, then shows this text — so they read a line, press Weiter, read the next. The coming texts show faint underneath. An empty text takes it off.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `text` | string | yes |  | What to speak now. |

*Returns:* Text "teleprompter shows the text", "teleprompter waits for Weiter, then shows the text" (a later one), or "teleprompter cleared".

```
teleprompt text="text"
```

### `avatar`

Show the presenter's camera picture, round and mirrored, in a corner of the window, over everything (the virtual mouse included) — so it is in the recording. show=<position> shows it, or moves it there while the camera keeps running; camera=<n> picks the camera (0 the first, default); diameter=<points> sets how wide it is drawn (default: a share of the window height). In a screen recording (recording_start area=screen) the avatar is laid over the whole screen at the same spot, so a dialog or browser can't hide it. hide takes it away; a recording goes on. When a script that showed it ends, it goes too. In a script: `avatar show=bottom_right`, `avatar show=top_left diameter=240`, `avatar hide`.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `camera` | number | no |  | Which camera: 0 is the first (the built-in one on a laptop), 1 the next …; default 0. |
| `diameter` | number | no |  | How wide the round picture is drawn, in points; default is a share of the window height. Goes with show. |
| `hide` | boolean | no |  | Take the avatar away (in a script just: avatar hide). |
| `show` | string | no | bottom_right \| bottom_left \| top_left \| top_right | Where: bottom_right, bottom_left, top_left or top_right. |

*Returns:* Text "avatar shows camera N at POSITION", "avatar moved to POSITION", "avatar hidden" or "no avatar was shown". Whether the camera runs is in the window report (avatar.status: starting, live or failed: why).

```
avatar
```

### `replay_speed`

Set how fast the visible cursor plays its moves, clicks and pauses: 1 is normal, 2 twice as fast, 0.5 half as fast (0.25 to 4). A long press is never made shorter than it must be. Without speed, it reports the current one. Returns {"speed": ...}.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `speed` | number | no |  | The replay speed: 1 normal, 2 twice as fast, 0.5 half as fast (kept between 0.25 and 4). |

*Returns:* JSON {"speed": N} — the speed now in use.

```
replay_speed
```

### `text_title`

Show a standing title over the window (e.g. the app's name), kept until it is replaced or cleared, like the text in TikTok or tutorial videos: wrapped on a rounded box, fading in and out. An empty text removes it. It does not wait; add wait to hold the scene. Defaults: top centre, 40 pt, no time limit. Headline and subtitle are independent — both can show at once.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `text` | string | yes |  | The caption. An empty text takes the current one away. |
| `bg_color` | string | no |  | Box colour as #RRGGBB, #RRGGBBAA or r,g,b,a (default black at 70%). Also accepted as bg-color. |
| `color` | string | no |  | Text colour as #RRGGBB, #RRGGBBAA or r,g,b,a with 0-255 (default white). |
| `duration` | number | no |  | How long it shows, in seconds (0 keeps it until replaced). |
| `font` | number | no |  | Font size in points. |
| `horizontal` | string | no | left \| center \| right | Where it sits horizontally, and how its lines align (default center). |
| `opacity` | number | no |  | Overall opacity from 0 to 1 (default 1). |
| `vertical` | string | no | top \| center \| bottom | Where it sits vertically. |

*Returns:* JSON {"shown": true, "duration": seconds}, or {"shown": false} when the text was empty (the caption is taken away).

```
text_title text="text"
```

### `text_subtitle`

Show the subtitle that says what is happening, replaced each time it is called, like the text in TikTok or tutorial videos: wrapped on a rounded box, fading in and out. An empty text removes it. It does not wait; add wait to hold the scene. Defaults: bottom centre, 28 pt, 3 seconds. Headline and subtitle are independent — both can show at once.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `text` | string | yes |  | The caption. An empty text takes the current one away. |
| `bg_color` | string | no |  | Box colour as #RRGGBB, #RRGGBBAA or r,g,b,a (default black at 70%). Also accepted as bg-color. |
| `color` | string | no |  | Text colour as #RRGGBB, #RRGGBBAA or r,g,b,a with 0-255 (default white). |
| `duration` | number | no |  | How long it shows, in seconds (0 keeps it until replaced). |
| `font` | number | no |  | Font size in points. |
| `horizontal` | string | no | left \| center \| right | Where it sits horizontally, and how its lines align (default center). |
| `opacity` | number | no |  | Overall opacity from 0 to 1 (default 1). |
| `vertical` | string | no | top \| center \| bottom | Where it sits vertically. |

*Returns:* JSON {"shown": true, "duration": seconds}, or {"shown": false} when the text was empty (the caption is taken away).

```
text_subtitle text="text"
```

### `clear_overlays`

Remove both captions (the title and the subtitle) from the window at once.

No parameters.

*Returns:* JSON {"cleared": true}.

```
clear_overlays
```

### `recording_start`

Start recording to an .mp4 video (H.264, encoded inside the app). area=window (the default) records only CncCraft's own window — a dialog in its own window (the plugins window) or a web browser over it are not in it. area=screen records the whole screen's visible area (without the menu bar and the Dock), so other windows, the plugins dialog and a browser are captured too; on screen the avatar is laid over everything so it is never hidden, and the desktop icons are hidden for the recording and put back (where they were) when it stops. area=screen is macOS only and needs the system's Screen Recording permission (System Settings › Privacy & Security › Screen Recording). The sound comes from the avatar: if the avatar is shown (avatar show=…) its microphone is recorded, lip-synced; with no avatar the video is silent. Stop it with recording_stop. For area=window set the window size with window first, since the video keeps the size it starts with.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `file` | string | yes |  | Absolute path of the .mp4 file to write. |
| `area` | string | no | window \| screen | What to capture: window (CncCraft's window, the default) or screen (the whole screen, macOS only). |
| `fps` | number | no |  | Frames per second (default 30, 1 to 60). |
| `max_side` | number | no |  | Largest side of the video in pixels (default 3840, so a Retina window keeps its full sharpness). A bigger picture is shrunk just enough, keeping its proportions; the video never exceeds 4K (3840 × 2160, or 2160 × 3840 upright), the most the encoder takes. |

*Returns:* JSON {"recording": path, "fps": N, "sound": bool, "area": "window"|"screen"}.

```
recording_start file="text"
```

### `recording_stop`

Stop the video recording and close the .mp4 file. Returns where it was written and how long it is.

No parameters.

*Returns:* JSON {"file", "frames", "pictures" (distinct pictures; fewer than frames means the video stutters where pictures were held), "seconds", "width", "height"}.

```
recording_stop
```

### `text_fit`

Pour a text into a closed outline so it fills it ("Envelope"): the text bends and stretches to the shape and follows every change of it. Give the text's id and the outline's id (a closed polyline, spline, circle, ellipse, rectangle or polygon). Leave outline out to take the text back out again.

| Parameter | Type | Required | Values | Meaning |
|---|---|---|---|---|
| `text` | string | yes |  | The id of the text shape. |
| `outline` | string | no |  | The id of the closed shape to pour it into; leave out to release the text. |

*Returns:* JSON {"text": id, "outline": id or null}.

```
text_fit text="text"
```

## Example scripts

### Draw a part, cut it out and show it in 3D

```
# a 300 x 200 mm plywood board
replay_speed speed=1
new_job width=300 height=200 thickness=18 material=Plywood
text_title text="CncCraft — CAM for the hobbyist"
text_subtitle text="A round pocket in two steps" duration=3
c = draw_circle cx=150 cy=100 radius=40
add_toolpath kind=pocket shape_ids=[$c.id]
r = draw_rectangle cx=150 cy=100 width=240 height=160 corner_radius=10
add_toolpath kind=cutout shape_ids=[$r.id]
view mode=3d
toolpath_preview
wait time=2
```

### Snap a shape onto construction lines

```
new_job width=300 height=200
g = guide_add axis=vertical offset=50
h = guide_add axis=horizontal offset=150
s = draw_rectangle cx=150 cy=100 width=60 height=40
text_subtitle text="Drag it onto the guides"
drag_shape id=$s.id left=51 top=149     # lands on x=50 / y=150 and attaches
wait time=1
guide_move id=$g.id offset=80           # the attached shape follows the line
guides_lock_all
```

### Tie shapes together with dimensions

```
new_job width=300 height=200
a = draw_rectangle cx=80 cy=100 width=60 height=40
b = draw_circle cx=200 cy=100 radius=20
text_subtitle text="The circle keeps 40 mm to the rectangle"
dimension shape1=$a.id location1=right shape2=$b.id location2=left value=40
dimension shape1=plate location1=left shape2=$a.id location2=left value=30
drag_shape id=$a.id left=30 top=150     # up: the circle follows, both distances hold
```

### Use the menus and panels like a person

```
panel_milling_open
edit_select_all
edit_duplicate
press_key key=z cmd=true                 # undo, shown as keycaps
panel_tools_close
text_subtitle text=""               # remove the subtitle
```

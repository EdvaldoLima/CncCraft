# [2.27.0](https://github.com/freegroup/CncCraft/compare/v2.26.0...v2.27.0) (2026-12-13)


### Features

* autosave and crash recovery: while the drawing has unsaved changes a copy of it is put aside every minute in the program's data folder (written in the background, the project file stays untouched); saving, "Don't save", opening another file or a new job removes it; after a crash, a forced quit or a power cut the next start asks "Restore unsaved work?" with the file name and the time of the copy: Restore opens the drawing for its file again but unsaved (●) until saved, Discard deletes the copy, × asks again at the next start; a program still running holds a lock on its copy, so a second one never offers it ([b848d61](https://github.com/freegroup/CncCraft/commit/b848d617d9d45f296e9d369d505929c0ce9eaa8f)), closes [#94](https://github.com/freegroup/CncCraft/issues/94)

# [2.26.0](https://github.com/freegroup/CncCraft/compare/v2.25.0...v2.26.0) (2026-12-12)


### Features

* single-line fonts for engraving and stencil text: Relief SingleLine and Twin Sans come with the program, their letters open strokes of smooth curves for the slot toolpath (Relief with its kerning); "Stencil" holds the insides of the letters (O, A, B …) with bridges of a width to set (3 mm); the letter spacing is a number field with ▲▼ and ↑↓ (⇧ ten steps); the font list stays as tall as it should after a search, shows the built-in font by its name alone, and alignment and line spacing of a text are gone again (its lines stand centred, as far apart as the font sets them) ([88b891f](https://github.com/freegroup/CncCraft/commit/88b891f12caa473139507f3a7bb93f47a2c59498)), closes [#126](https://github.com/freegroup/CncCraft/issues/126)

# [2.25.0](https://github.com/freegroup/CncCraft/compare/v2.24.0...v2.25.0) (2026-12-12)


### Bug Fixes

* a formula nested more than 100 levels deep (brackets, signs, powers) is reported as too deep instead of running the stack out and ending the program (Closes [#52](https://github.com/freegroup/CncCraft/issues/52)) ([4ede0db](https://github.com/freegroup/CncCraft/commit/4ede0db5ca2e10085cb9da6a709af816e486d1b5))
* a plugin shape whose formula failed and then works out to the values it is drawn with no longer keeps the old problem; a plugin that fails with exactly those values still says so (Closes [#45](https://github.com/freegroup/CncCraft/issues/45)) ([0b9a257](https://github.com/freegroup/CncCraft/commit/0b9a25750b2e590005d5fae5e473c9719a849d25))
* a point taken out of a scanned outline leaves its two neighbours where they were, joined with a straight line, instead of fitting the stretch anew (which could give an arc far off it, even a loop) ([a23f709](https://github.com/freegroup/CncCraft/commit/a23f7099a997d85d90da78143b17174f5fba4192))
* a slot along an open line keeps a point given twice over (or a hair apart) once, so its offset no longer leaves a corner on the line where the cutter cut into the part (Closes [#29](https://github.com/freegroup/CncCraft/issues/29)) ([55ec411](https://github.com/freegroup/CncCraft/commit/55ec411f86d0cee95fe6d41407cadd5c1fac1217))
* a variable is renamed when its name field is left, not on every keystroke; a name that is taken or breaks the rules is marked red while typing, stays with its reason under the field, renames nothing and keeps the dialog from being finished (Closes [#46](https://github.com/freegroup/CncCraft/issues/46)) ([c4c88f9](https://github.com/freegroup/CncCraft/commit/c4c88f9839091eac0196826b66bcca19934bc8cd))
* a variable name holds only a-z, A-Z, 0-9 and _ and starts with a letter; a name that breaks this says under its field which characters are allowed and is not taken over, since an umlaut could be named but never read in a formula (Closes [#42](https://github.com/freegroup/CncCraft/issues/42)) ([386eb67](https://github.com/freegroup/CncCraft/commit/386eb67210d26784b06d896aff5cf7850eea9144))
* in the scan window any scroll zooms the picture, with no ⌘ needed (a smoothly scrolling mouse only moved it there, and macOS tells that window of no ⌘ while the drawing is in front); a note at the picture's bottom right says how to zoom and move it ([5942527](https://github.com/freegroup/CncCraft/commit/5942527059cbb9c8f4a2d5c7c163b2488cba470d))
* on a trackpad two fingers move the drawing both ways, a pinch or ⌘ + scroll zooms; a mouse wheel still zooms toward the pointer and ⇧ + wheel moves sideways (Closes [#79](https://github.com/freegroup/CncCraft/issues/79)) ([d37257c](https://github.com/freegroup/CncCraft/commit/d37257c1f4d41bea033b7fb765e862108cdc3526))
* the module text of the menus names the menus there are, and the buttons to reset the simulated material and to choose the language say in their tooltip what they do (Closes [#78](https://github.com/freegroup/CncCraft/issues/78)) ([90f7448](https://github.com/freegroup/CncCraft/commit/90f7448e24326d78c2c52552366951d7a65730bb))
* the shortcut list no longer names ⌘⇧ + arrow keys, which move the selection by the same step as the arrow keys alone; ⇧ moves ten times as far, as it says (Closes [#76](https://github.com/freegroup/CncCraft/issues/76)) ([b03ef95](https://github.com/freegroup/CncCraft/commit/b03ef95ec35cff7acabd1e952bcb5205fe595c52))


### Features

* + and - zoom about the middle of the view, F5 zooms to the selection, and holding Space while dragging moves the view; Space now ends a line when it is let go without a drag (Closes [#112](https://github.com/freegroup/CncCraft/issues/112)) ([2ed0599](https://github.com/freegroup/CncCraft/commit/2ed0599cb8238c4bb1a2ca8cb0a56c767393a944))
* a DXF that names no unit asks whether it was drawn in mm or inches (more units are read from the file now), and one with several layers lists them to pick which come in and whether each goes onto a CncCraft layer of its name; a reload reads the file the same way (Closes [#66](https://github.com/freegroup/CncCraft/issues/66), closes [#68](https://github.com/freegroup/CncCraft/issues/68)) ([9035935](https://github.com/freegroup/CncCraft/commit/90359351a7692f202beb0acf1b1e099247ea3941))
* a text's lines can be aligned left, centred or right, its letter and line spacing set in percent, and letter pairs are kerned as the font says (texts from older files keep their layout); a CR is dropped, a tab is four blanks, trailing blanks take no room, and a character the font lacks is named in a warning (Closes [#116](https://github.com/freegroup/CncCraft/issues/116)) ([c7d2297](https://github.com/freegroup/CncCraft/commit/c7d2297eadb81e5cc927b149b88d41753840c478))
* the gallery has a hexagon plugin sized by its width across flats, e.g. to hold a nut, with a bolt hole if wanted (Closes [#117](https://github.com/freegroup/CncCraft/issues/117)) ([da19cba](https://github.com/freegroup/CncCraft/commit/da19cba94ce58fac4091b65d359839fa2b3e04ba))
* the picture in the scan window zooms toward the pointer with the mouse wheel, a pinch or ⌘ + scroll and moves with a drag or two fingers on the trackpad; Fit view at its top right shows it whole again, and clicks on the zoomed picture work as before ([6ae90e5](https://github.com/freegroup/CncCraft/commit/6ae90e5c7720ccf576e42846a55616991d9390a8))
* the scan window works on one outline, a Bezier path: a click on a point shows its handles to be dragged, a double click makes it a corner or a Bezier point, and an edge round all the way is shown as a circle with its diameter; the sliders act on the outline as changed (never on the picture again), ⌘Z (Ctrl+Z) undoes in the window's own history, and Import (was Save) puts each edge into the drawing exactly as shown, as a path or a circle of its own ([2d8125a](https://github.com/freegroup/CncCraft/commit/2d8125a50e2ef29425b66f0d1f3bd10714d96c21))

# [2.24.0](https://github.com/freegroup/CncCraft/compare/v2.23.12...v2.24.0) (2026-12-11)


### Bug Fixes

* a paste refused for its unit is told in a window in the middle; the job window's size fields carry their unit like the other length fields, its fixed unit is a read-only field and its labels sit level with their fields ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([062653a](https://github.com/freegroup/CncCraft/commit/062653ab11faad7d0a553b25450ef005727db992))


### Features

* a document has one unit: formulas and variables are written in it and their lengths kept in mm, so 3/4 is 19.05 mm in an inch document; len() and feed() write lengths and feeds in it, the problem list among the first ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([8563cd9](https://github.com/freegroup/CncCraft/commit/8563cd946ef3d90def52a9b8ea9d0a6fc12e21b9))
* a drawing is exported in the document's unit unless another is chosen, the scan says its scale in it, and the help explains that a document's unit is chosen once and every number, formula and variable is written in it, also when copying (Closes [#40](https://github.com/freegroup/CncCraft/issues/40)) ([d56210a](https://github.com/freegroup/CncCraft/commit/d56210ad9b1d6abe0acf34c074bf4bfc7f8429ef))
* a middle typed into the properties panel is held by a distance from the plate's left or bottom edge, like a typed width or height; the field shows its formula, the dimension line its value ([85dd2fe](https://github.com/freegroup/CncCraft/commit/85dd2fe54a51ca201ffacbb5f3a9b7da979c262e))
* a script writes its lengths in the document's unit and gets them back in it from state, guides_list and list_tools; new_job takes unit=in for an inch document, and the command descriptions and the agent guide say so ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([7f21766](https://github.com/freegroup/CncCraft/commit/7f2176673385028f74ca3d0212f6e67c0286e1d1))
* an inch document shows and takes every length in inches: the fields of the job, the toolpaths, the tools, the materials, the properties, the dimensions, constraints, corners, guides, plugins and scans, the status line, rulers and grid, the warnings and the G-code header; the unit is chosen when the job is created and stays fixed ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([4f6ad69](https://github.com/freegroup/CncCraft/commit/4f6ad698b5ba814fa8ce1ffd17e179619c5684ad))
* shapes copied in a document of one unit are not pasted into one of the other; a message says why, as their formulas are written in the unit they come from ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([50626b8](https://github.com/freegroup/CncCraft/commit/50626b8b6d2822aeb818830a6e046414071a247f))
* the sizes in the properties panel behave like the size fields in the drawing: they show their formula with its result, take a number, a formula or variables, and keep what is typed only when it was changed ([#40](https://github.com/freegroup/CncCraft/issues/40)) ([3ef2646](https://github.com/freegroup/CncCraft/commit/3ef2646c25e8686e8e10bdeaa6a196bee314304b))

## [2.23.12](https://github.com/freegroup/CncCraft/compare/v2.23.11...v2.23.12) (2026-12-11)


### Bug Fixes

* a pocket or profile takes only closed shapes, and a shape of one that is opened later is an error of the document about the toolpath and the shape, so no G-code is made from it, instead of a misleading 'tool too big' or a cut on the line; open lines are cut with a slot (Closes [#27](https://github.com/freegroup/CncCraft/issues/27)) ([863bbb7](https://github.com/freegroup/CncCraft/commit/863bbb7f1e56e951ef7fed117c91febabd5b1e5a))
* the tooltip of a problem badge lists the problems without the line on what a click does ([6b022e5](https://github.com/freegroup/CncCraft/commit/6b022e539fca398a31b5f7d789c1fdceafa36541))

## [2.23.11](https://github.com/freegroup/CncCraft/compare/v2.23.10...v2.23.11) (2026-12-11)


### Bug Fixes

* the shortcut texts for point on line and tangent and the script command names for dimension and horizontal/vertical are translated, and the translation test now finds texts given to tr! too, which it never did ([bdeac81](https://github.com/freegroup/CncCraft/commit/bdeac813400099ec5edcd2e8a4bf9ce417c52eea))

## [2.23.10](https://github.com/freegroup/CncCraft/compare/v2.23.9...v2.23.10) (2026-12-11)


### Bug Fixes

* the built-in generic post waits for the spindle after each start, and a copy kept from before gets the dwell too (Closes [#17](https://github.com/freegroup/CncCraft/issues/17)) ([64d24db](https://github.com/freegroup/CncCraft/commit/64d24db3c2bf8ebb128c4102708a60a10f1539b7))

## [2.23.9](https://github.com/freegroup/CncCraft/compare/v2.23.8...v2.23.9) (2026-12-11)


### Bug Fixes

* a formula that can't be worked out or gives an impossible value is no longer ignored: everything wrong in the document is gathered in one list of errors and warnings, each naming the parts it is about; a red (!) or yellow badge on the toolpath row, the distance value, the shape's size, the construction line and in the properties opens one problems window with all entries, those of that part marked, and pointing at an entry lights up its parts in the drawing; while there is an error no G-code is made, so export, simulation and preview wait until it is fixed, while a cut deeper than the material stays a warning (Closes [#44](https://github.com/freegroup/CncCraft/issues/44)) ([822bebd](https://github.com/freegroup/CncCraft/commit/822bebdebcec867907c1c51bf14639b925dd7bef))
* a shape with a problem shows its badge at its upper right corner while its sizes are not drawn, not only once it is chosen, and the problems window no longer grows by itself: its buttons sit in a bar at the bottom and the list takes the room above ([cade9f6](https://github.com/freegroup/CncCraft/commit/cade9f6e7228ebe8ee974d7b9b1a42a58892517a))
* a toolpath with a long name keeps its pencil and bin within reach: the buttons and the time take their place on the right first, the name is cut short in the room that is left, and the whole row counts as pointed at ([1d0e752](https://github.com/freegroup/CncCraft/commit/1d0e752b015902e72e2840db3588831c7f8fdc2b))
* the problems window comes up in the middle of the app and can be moved and resized, its list growing with it ([a9704d7](https://github.com/freegroup/CncCraft/commit/a9704d7d10c4845f23decf2f8332a42672d113a1))
* the problems window has a fixed size and can only be moved; its list scrolls in a fixed height between the heading and the button ([c8adfae](https://github.com/freegroup/CncCraft/commit/c8adfae3a4489c661c9fc1c1e3807ed50fa85d5c))

## [2.23.8](https://github.com/freegroup/CncCraft/compare/v2.23.7...v2.23.8) (2026-12-10)


### Bug Fixes

* no comment, help text or translation says any more that something is done as in another program: each such remark now describes the behaviour itself, the bone pattern's help text loses its "wie im Original", test names follow, and the clean-room guard also catches these remarks (follow-up to [#82](https://github.com/freegroup/CncCraft/issues/82)) ([8ecf2ca](https://github.com/freegroup/CncCraft/commit/8ecf2ca4959104c8a71eaa83cec656ed52015e84))
* no comment, text or translation carries machine addresses, internal routine or class names of the original or references to working notes any more: each such note is rewritten as the behaviour it describes, the keyboard-shortcut list drops its provenance tooltips, and a test guards against them coming back (Closes [#82](https://github.com/freegroup/CncCraft/issues/82)) ([e2bbba7](https://github.com/freegroup/CncCraft/commit/e2bbba7d8ee23633b06b89330e55795aff8e5aa1))

## [2.23.7](https://github.com/freegroup/CncCraft/compare/v2.23.6...v2.23.7) (2026-12-10)


### Bug Fixes

* a failed export of G-code, a drawing or a post-processor opens a window naming the file and why, as a failed save does, and a drawing is exported with the safe write so a file of that name stays as it was; a failed import, reload, post-processor import or image load shows a toast in the error colour, which stays longer than an ordinary one (Closes [#67](https://github.com/freegroup/CncCraft/issues/67)) ([d4a41a5](https://github.com/freegroup/CncCraft/commit/d4a41a5e265dfed52134dd24888a520bdecda5ec))
* an arc stretched unevenly inside a group or a selection stays an open line with its ends where they were stretched to, instead of becoming a closed full ellipse that changed every toolpath on it (Closes [#14](https://github.com/freegroup/CncCraft/issues/14)) ([388d44f](https://github.com/freegroup/CncCraft/commit/388d44fc9c03d9c3be05f2bec69962f21004988b))
* overlapping closed outlines are merged into one area instead of one becoming a hole of the other: two circles drawn over each other are pocketed whole, and joined script letters such as "qd" keep one outline the cutter goes round, not through; a ring is a hole only when it lies wholly inside another, and a ring crossing itself is mended into a proper area (Closes [#9](https://github.com/freegroup/CncCraft/issues/9)) ([621d7ae](https://github.com/freegroup/CncCraft/commit/621d7ae1786436c1d8f800fc2afa5e9d3596571b))
* union, subtract and intersect work on the selected closed shapes only and are offered only when there are at least two: an open line in the selection is left out and stays as it was instead of vanishing, and the disabled buttons say why (Closes [#15](https://github.com/freegroup/CncCraft/issues/15)) ([1e17d5a](https://github.com/freegroup/CncCraft/commit/1e17d5ab1b99c5c0f79cbda87b5386f9406f5e32))

## [2.23.6](https://github.com/freegroup/CncCraft/compare/v2.23.5...v2.23.6) (2026-12-10)


### Bug Fixes

* a pattern whose count a variable drives past 2000 pieces no longer runs out of memory: the pieces are counted before any is placed, the copies stay as they were, and a toast says the count was discarded (Closes [#6](https://github.com/freegroup/CncCraft/issues/6)) ([313609b](https://github.com/freegroup/CncCraft/commit/313609b21b332f3b986cf339f364f1951dfd5d22))
* a peck depth below 0.5 mm or a stepdown below 0.1 mm can no longer hang the calculation: the dialogs hold the fields at that least value, visibly, and the toolpath calculation uses it too (Closes [#5](https://github.com/freegroup/CncCraft/issues/5)) ([b4972d6](https://github.com/freegroup/CncCraft/commit/b4972d631994be7476eda3aa1184be0dc040569e))
* climb and conventional milling are no longer swapped for pockets, inside profiles, inside slots and the V-carve floor: the ring direction now follows which side keeps its material, so climb always has the wall that stays on the right of the cutter (Closes [#7](https://github.com/freegroup/CncCraft/issues/7)) ([9ca2c16](https://github.com/freegroup/CncCraft/commit/9ca2c166838948dfe6c50bca9b166ad2bd933b19))
* the climb and conventional icons show the cutter's travel as an arrow over the cutter, not under the stock where it read as the workpiece moving, and both show the spindle turning clockwise ([dc2e39a](https://github.com/freegroup/CncCraft/commit/dc2e39aae53a8b61fe564666dddbdeff7f9af18b))
* typing an unclosed "(" or "{" in the post-processor editor no longer freezes the app: an open "(" is coloured as a comment to the end of the line, an open "{" red, and the highlighter always moves on (Closes [#2](https://github.com/freegroup/CncCraft/issues/2)) ([6f8e65c](https://github.com/freegroup/CncCraft/commit/6f8e65c0b25f23e66be689814037e7c465281e31))

## [2.23.5](https://github.com/freegroup/CncCraft/compare/v2.23.4...v2.23.5) (2026-12-10)


### Bug Fixes

* a profile cuts part by part: the holes of one part, then its outer edge, then the next part, instead of all holes first, so the cutter crosses the sheet once and each part is done before the next begins (Closes [#142](https://github.com/freegroup/CncCraft/issues/142)) ([cff3927](https://github.com/freegroup/CncCraft/commit/cff392757d45436a2212b6214ede93071cf546de))
* a toolpath whose start depth is not above its target depth shows a red badge and cuts nothing instead of silently vanishing from the export; the editor lists the start depth above the target depth with a sketch of both beside them (Closes [#22](https://github.com/freegroup/CncCraft/issues/22)) ([3354407](https://github.com/freegroup/CncCraft/commit/3354407dbbcb616399dd6ad57ad970dce72e8553))
* the English translations hold each text once, so "Snapping" and "Calculation failed" are no longer defined twice, and a test keeps every translation file free of repeated texts ([37c2f4c](https://github.com/freegroup/CncCraft/commit/37c2f4c85ac0da522b8829d68ea3dd5b70632e08))

## [2.23.4](https://github.com/freegroup/CncCraft/compare/v2.23.3...v2.23.4) (2026-12-10)


### Bug Fixes

* a post-processor with an unknown placeholder or a stray brace can't be saved and its placeholders show red, and G-code with a brace among its commands is not exported (Closes [#36](https://github.com/freegroup/CncCraft/issues/36)) ([660a42e](https://github.com/freegroup/CncCraft/commit/660a42e0a4bd0bce127efe5eb768365d2c76a96d))
* a spindle speed of 0 rpm is never exported as S0 M3: the dialogs start at 1000 rpm, such a toolpath shows a red badge and the export stops with a message naming it (Closes [#16](https://github.com/freegroup/CncCraft/issues/16)) ([c3aec3b](https://github.com/freegroup/CncCraft/commit/c3aec3ba357d2361f4afe87a7afcfe61fb58ed9e))

## [2.23.3](https://github.com/freegroup/CncCraft/compare/v2.23.2...v2.23.3) (2026-12-10)


### Bug Fixes

* G-code never says -0.000, and toolpaths with a number that is NaN or infinite are not exported: the export stops before the file dialog with a message naming the toolpath (Closes [#34](https://github.com/freegroup/CncCraft/issues/34)) ([2e863c9](https://github.com/freegroup/CncCraft/commit/2e863c9bcab72e20b3dd2bcef2e2c98c81105bcf))

## [2.23.2](https://github.com/freegroup/CncCraft/compare/v2.23.1...v2.23.2) (2026-12-10)


### Bug Fixes

* a change is known at once to the question before quitting, not up to half a second later, so Quit or Cmd+Q right after it asks about saving (Closes [#62](https://github.com/freegroup/CncCraft/issues/62)) ([a9bc328](https://github.com/freegroup/CncCraft/commit/a9bc3282bbb63a763bbf95237bef090e4ad23419))
* a move down never sinks faster than the plunge feed: its feed is the cutting feed capped at plunge feed / sin(angle), so steep ramps on small holes slow down and flat ramps keep the full feed (Closes [#19](https://github.com/freegroup/CncCraft/issues/19)) ([a727a25](https://github.com/freegroup/CncCraft/commit/a727a25c51aa66a8200760eacc06c53a02c9b4ff))
* a project that could not be read back (a number that is NaN or infinite, or serialisation failing) is not saved: the old file stays, the document stays unsaved and a window says why (Closes [#65](https://github.com/freegroup/CncCraft/issues/65)) ([f2b1952](https://github.com/freegroup/CncCraft/commit/f2b195219ef7a73fc9873954b6e1e065c88d8743))
* a recent project on the start page and the script command new_job ask about unsaved changes before they replace the drawing; the script is told and its job follows the answer (Closes [#11](https://github.com/freegroup/CncCraft/issues/11)) ([d9baa95](https://github.com/freegroup/CncCraft/commit/d9baa95a9afa77adba7d863024b96384cacc87d7))

## [2.23.1](https://github.com/freegroup/CncCraft/compare/v2.23.0...v2.23.1) (2026-12-10)


### Bug Fixes

* a profile cuts the contours lying inside others first, so the hole of a letter like "e" is cut before its outer edge frees the part (Closes [#141](https://github.com/freegroup/CncCraft/issues/141)) ([001cc61](https://github.com/freegroup/CncCraft/commit/001cc6138e5b9e461bd65db5379db420b4812dc4))

# [2.23.0](https://github.com/freegroup/CncCraft/compare/v2.22.1...v2.23.0) (2026-12-09)


### Bug Fixes

* a pocket whose stepover is larger than the cutter is named as a problem, as ridges stay standing between its passes; the stepover itself is left as set (Closes [#20](https://github.com/freegroup/CncCraft/issues/20)) ([f026f7a](https://github.com/freegroup/CncCraft/commit/f026f7aebb4302660e4d57d92865f273ead03cce))
* no rapid goes below the safe height: a rapid down is fast to the safe height and fed from there, a move across below it is fed; only straight up out of a cut stays a rapid (Closes [#32](https://github.com/freegroup/CncCraft/issues/32)) ([7f1536c](https://github.com/freegroup/CncCraft/commit/7f1536c847f1a4c3be06cc48f0f92851511c1205))


### Features

* a G-code file's comments are written in the interface's language when its letters are Latin, else in English, so they stay readable as plain ASCII ([ee1095b](https://github.com/freegroup/CncCraft/commit/ee1095b63dfe0a72e80849cdd92b5bb2321cba82))
* the interface ships Noto Sans SC (a 2 MB subset of the common simplified Chinese characters, SIL Open Font License) as a fallback font, so Chinese text never shows as boxes ([d9a834c](https://github.com/freegroup/CncCraft/commit/d9a834c8434cbaa18339d984d917916046688c07))
* the interface speaks Simplified Chinese, chosen by itself on a Chinese system (zh-CN, zh-SG, zh-Hans); traditional Chinese systems get English ([#139](https://github.com/freegroup/CncCraft/issues/139)) ([d96c922](https://github.com/freegroup/CncCraft/commit/d96c922a5e4f116482ccc569d7584101ffaeef56))
* until the user picks a language the interface follows the system's at every start, English when it is none of ours; only a language picked is remembered ([5d529b7](https://github.com/freegroup/CncCraft/commit/5d529b79be602c6ce9e088d2b1605f274d4769c6))

## [2.22.1](https://github.com/freegroup/CncCraft/compare/v2.22.0...v2.22.1) (2026-12-09)


### Bug Fixes

* a toolpath cutting more than 0.5 mm deeper than the material is named as a problem, into the spoilboard or, with Z zero on the bed, into the bed; each toolpath keeps a list of problems that every step adds to, shown as a red badge with their count on its row, named on hover and listed in a window on a click (Closes [#23](https://github.com/freegroup/CncCraft/issues/23)) ([0e04b5a](https://github.com/freegroup/CncCraft/commit/0e04b5a85fc51907530c6239ba5c4a5a12a68ccf))
* after a tool change or a hook that pauses the machine the height is unknown, so the next toolpath first lifts Z alone to home height before going sideways (Closes [#4](https://github.com/freegroup/CncCraft/issues/4)) ([eea1ef2](https://github.com/freegroup/CncCraft/commit/eea1ef25c1e30160471594d59ddb4d4a5e4d61e0))
* the problems window draws its red dots instead of a bullet the font lacks, and the badge's hover lists them with dashes ([e887416](https://github.com/freegroup/CncCraft/commit/e88741672fa7be7b9f50d5aa331a1b5885ea57f1))

# [2.22.0](https://github.com/freegroup/CncCraft/compare/v2.21.0...v2.22.0) (2026-12-09)


### Bug Fixes

* a post-processor's file extension is taken without a leading dot and only of letters, digits, _ and -; the dialog frames a wrong one red, says why and does not save it (Closes [#41](https://github.com/freegroup/CncCraft/issues/41)) ([e1d7169](https://github.com/freegroup/CncCraft/commit/e1d71699f0f120fd822e085ce9017f90c33018b3))
* the G-code's first move lifts Z alone to home height before going sideways, whatever the post-processor's job start holds, and a rapid never goes sideways and down at once (Closes [#3](https://github.com/freegroup/CncCraft/issues/3)) ([708838e](https://github.com/freegroup/CncCraft/commit/708838e9f102448d6aeff5c5877b886048ced149))


### Features

* a built-in post-processor for the RichAuto DSP (A11) writes .tap files as ArtCAM does: commands only, one a line, without spaces; shipped posts of before get the set-up with its comments ([#140](https://github.com/freegroup/CncCraft/issues/140)) ([4fc2912](https://github.com/freegroup/CncCraft/commit/4fc2912c3bc4b0abd8781cf9699d194d63642a62))
* a post-processor can leave out the header, comments and blank lines and write its lines without spaces; every line of a G-code file ends with CR LF, and the built-in posts explain each line of the set-up ([#140](https://github.com/freegroup/CncCraft/issues/140)) ([b41d9ce](https://github.com/freegroup/CncCraft/commit/b41d9cefd66dc8121ff3b8da139a3eba07b4335f))
* the modal set-up (G90 G17 G40 G49 G80 G94) is part of the post-processor's job start, one command a line; posts of before get it once when read, and the writer puts every control command of a hook on a line of its own ([#140](https://github.com/freegroup/CncCraft/issues/140)) ([6b275a0](https://github.com/freegroup/CncCraft/commit/6b275a0a37e3e5a4f18750e3de4c3a8ec921ce4a))

# [2.21.0](https://github.com/freegroup/CncCraft/compare/v2.20.0...v2.21.0) (2026-12-09)


### Bug Fixes

* a short arc of the simplified outline no longer goes the long way round a large circle, drawn as a stray line across the picture ([4ecf8bb](https://github.com/freegroup/CncCraft/commit/4ecf8bb8a8540358ae8baddbd1c0c0e697652dce))
* on the still, the hint on clicking edges and holes stands under the picture in the accent colour, not in the column beside it ([c37a5ea](https://github.com/freegroup/CncCraft/commit/c37a5ea1717a5cb1c821124996c9877d414a09da))
* Simplify leaves the holes taken out as traced, so they no longer count in its lines, arcs and deviation ([1656d5d](https://github.com/freegroup/CncCraft/commit/1656d5d30442c7ac0c1f69f9d7874f5ce15ce37e))
* switching on Save as plugin puts the cursor into the plugin's name ([945d53b](https://github.com/freegroup/CncCraft/commit/945d53bf3b15a99b855125ce37897d228a3416d4))
* the plugin's name field, left empty, is framed red and says it is required until a name is typed ([d9005de](https://github.com/freegroup/CncCraft/commit/d9005de1aa8b4417233f64c431c521c2011a8ee0))
* the scan window shows the live outline again with Simplify off, and Simplify no longer crashes when pieces are joined across the start of the ring ([f95937c](https://github.com/freegroup/CncCraft/commit/f95937c929aa78ce48e3b768bd835cf245d49482))
* the scan window shows the whole calibration sheet with its tags, the outline still traced inside the frame only ([24bb618](https://github.com/freegroup/CncCraft/commit/24bb6188dacb5dea19c382de958a36b4d0fc4b7d))
* the scan window turns the picture of the sheet, tags and all, and traces the outline from the turned picture ([fd72952](https://github.com/freegroup/CncCraft/commit/fd729520bb7ff3cef969f1cf839bceae058baf4d))


### Features

* on the still, a click on a straight edge turns the picture until it lies level or upright; edges and holes light up under the pointer with a cursor and a word for what a click does, and holes taken out show solid grey ([d985cba](https://github.com/freegroup/CncCraft/commit/d985cba9987eda22a07883f3c54a93d5b3b74a56))
* on the still, a left click sets an edge straight and a right click takes a hole out or back in, also on the hole's edge; the hint beside the pointer says what each button does ([3c6e5f0](https://github.com/freegroup/CncCraft/commit/3c6e5f0b478bb089688d3ba39bae4a5cca3b1405))
* on the still, a right click on a point of the simplified outline removes it, its two pieces fitted anew as one, and it stays removed when a slider moves ([336a47e](https://github.com/freegroup/CncCraft/commit/336a47e34e9f5f9162df491c6ea64e5c0fee60eb))
* the scan window can simplify the outline into straight lines and circular arcs within a tolerance, in a new cnc-tracecraft crate kept apart from the trace ([a4d1a1d](https://github.com/freegroup/CncCraft/commit/a4d1a1d0671d928768bc199738b7469156868e19))
* the scan window goes in three steps, each with only its own controls: the intro, the live preview with camera and threshold, and the still with the shape's sliders, simplifying always on, and saving ([b36dfba](https://github.com/freegroup/CncCraft/commit/b36dfbaf4b3b49f9333958e426e189637d908e2d))
* the scan window remembers the camera chosen from each set of cameras by name and starts with it when that set is there again ([d2ef6ce](https://github.com/freegroup/CncCraft/commit/d2ef6ceb932f04bfe5a88cb91138b1409f6cd224))
* the scan window's Continue and Back buttons carry a drawn double chevron, after and before their words ([fcb6ea2](https://github.com/freegroup/CncCraft/commit/fcb6ea27bdc7a85be4ffc8303b8be76b3d158549))

# [2.20.0](https://github.com/freegroup/CncCraft/compare/v2.19.3...v2.20.0) (2026-12-09)


### Bug Fixes

* a scan opens the camera in the format the avatar takes, as larger ones a camera offers on a Mac (a C920's 800 × 600, a FaceTime camera's 1552 × 1552) send no picture ([a023a99](https://github.com/freegroup/CncCraft/commit/a023a9964feaeaf1ff0089e434fe585f0c3be187))
* a scan opens the camera in the sharpest smooth format, as the slow sharp ones of a webcam like the C920 send no picture on a Mac ([295862e](https://github.com/freegroup/CncCraft/commit/295862e33baaefd017ec3336e0df67ad2a5a7337))
* more room between the scan window's text and the line of how it goes ([bb7e151](https://github.com/freegroup/CncCraft/commit/bb7e1518428cb2afe04b89608c29afbb67035ebe))
* the calibration sheet link opens the sheet as a PDF in the system's viewer, to be printed from there, instead of asking where to save it ([1bc6d40](https://github.com/freegroup/CncCraft/commit/1bc6d40f7a52a853bffd2eec7198ad57931da170))
* the scan speaks of an object and its outline instead of a tool, and its set-up drawing shows the camera on a clamped arm over the sheet in one scene, in fixed colours ([aace03a](https://github.com/freegroup/CncCraft/commit/aace03a12fca3b5a3ff498fad855ad3f495db25d))
* the scan window goes in three steps – what it does, the sheet and the camera made ready with a drawing of how, then the scan – and starts the camera only for the scan ([d2d6bb9](https://github.com/freegroup/CncCraft/commit/d2d6bb95dd996760c365e6cae25dcab60ba959ea))
* the scan window goes in two steps: a first page with a picture of the set-up and the calibration sheet as a link in its text, then the scan with the picture beside it; every button sits in the bar at the bottom, and a missing sheet is no longer shown as an alarm ([c1d61e7](https://github.com/freegroup/CncCraft/commit/c1d61e72e731956218e97073c85820d62107778c))
* the scan window is a window of its own that can be moved and made large, its picture growing with it; its code lives under src/scan ([7e6095f](https://github.com/freegroup/CncCraft/commit/7e6095f01f1010994b8e83990719a7828f4141ea))
* the scan window opens over the main window, as large as it less 50 px, and never smaller than before ([b2d3751](https://github.com/freegroup/CncCraft/commit/b2d37515e9ed03746ed9f3ffd8228bc68e283d97))
* the scan window's first page is headed "Kontur eines Gegenstands importieren" ([a5c4c6f](https://github.com/freegroup/CncCraft/commit/a5c4c6fc2622f006b95c5657f359d0739478b1a7))
* the scan window's first page says to place the camera and scan, and that outlines kept as plugins make a library of one's own ([b76be2f](https://github.com/freegroup/CncCraft/commit/b76be2f391345a3cbb8703d74fad113173284adb))
* the scan window's set-up step shows a picture of the camera on a clamped arm over the sheet, with the height laid over it ([7712c1f](https://github.com/freegroup/CncCraft/commit/7712c1f12ffe71f43c06efa4dc4e1cb582a3fcab))
* vendor block 0.1.6 with an opaque Class type so the build no longer warns about a future hard error ([60c422f](https://github.com/freegroup/CncCraft/commit/60c422f2e83417b764b1212773191bb95f69a4f8))


### Features

* a calibration sheet for scanning tools: an A4 page with a frame of AprilTags, a light grey cross for the middle and a 100 mm bar, written as a true-to-size PDF ([8904f49](https://github.com/freegroup/CncCraft/commit/8904f49df76a367ff5c6460462a64bfce648bbfb))
* Scan tool takes a tool's outline with the camera, true to size, from the calibration sheet: live with its width and height, threshold, least area, smoothing and turning, a captured still to take holes out, and inserted as an outline or kept as a plugin ([c3244e3](https://github.com/freegroup/CncCraft/commit/c3244e33c0849e8c64c32491dcece51eb54a2a51))
* the calibration sheet is found in a camera picture and the picture is drawn again as the sheet seen straight from above, in millimetres, with the perspective and the lens's bending worked out from its tags ([23a020d](https://github.com/freegroup/CncCraft/commit/23a020d266e4642111c18771122d91e77baf1002))
* the tool's outline and its holes are traced on the rectified sheet, finer than a pixel, with a threshold, a least area and smoothing, and can be turned ([5f9a5ef](https://github.com/freegroup/CncCraft/commit/5f9a5ef71b18834b2bdf2bd40c076c12b16a8ed0))

## [2.19.3](https://github.com/freegroup/CncCraft/compare/v2.19.2...v2.19.3) (2026-12-08)


### Bug Fixes

* every properties panel reads label over field in its full width, and the font picker shows its text on the left as every combo box does ([e4440f3](https://github.com/freegroup/CncCraft/commit/e4440f39d02da655f60db0887018975a68fa60d2))
* Join closes a single path whose ends nearly meet, at the middle of the gap, and leaves the shapes alone when nothing is near enough to join (Closes [#53](https://github.com/freegroup/CncCraft/issues/53)) ([d6d7399](https://github.com/freegroup/CncCraft/commit/d6d739962fb7b4d677954c7c55953a589c6fd635))
* plugin values in the properties read label over field, with the unit inside the field and room between them; each group of the panel is set apart by a line ([3d15f80](https://github.com/freegroup/CncCraft/commit/3d15f80e1bdb2743f2897aa914c5ec5c156d47d1))
* the style of a text's font has a label of its own under the family ([7f28992](https://github.com/freegroup/CncCraft/commit/7f28992aab962cca206b6e20bda3ebe59db6472d))
* the style of a text's font is labelled Stil ([d839983](https://github.com/freegroup/CncCraft/commit/d8399836447a973e2393f5ae7109ed74223c11b1))

## [2.19.2](https://github.com/freegroup/CncCraft/compare/v2.19.1...v2.19.2) (2026-12-08)


### Bug Fixes

* a paste keeps the formulas the document can work out, the others become numbers, and images and vectors keep to their kind of layer (Closes [#70](https://github.com/freegroup/CncCraft/issues/70)) ([658bdad](https://github.com/freegroup/CncCraft/commit/658bdad1dd3a05f304dcca5f285a68bfedbe4f59))
* an image copied by ctrl-dragging gets an image layer of its own, as a pasted one does ([1fe1f32](https://github.com/freegroup/CncCraft/commit/1fe1f321459ec187baabdc628ddb0059310be89d))
* every program and plugin text has an English translation (Closes [#73](https://github.com/freegroup/CncCraft/issues/73)) ([49dea2e](https://github.com/freegroup/CncCraft/commit/49dea2e410f766cffc963ae9cc58b069cf27826d))
* images are no longer copied, pasted or duplicated; Ctrl-dragging one just moves it ([78eee28](https://github.com/freegroup/CncCraft/commit/78eee2815bcf44c890c08b798091f56980472893))

## [2.19.1](https://github.com/freegroup/CncCraft/compare/v2.19.0...v2.19.1) (2026-12-08)


### Bug Fixes

* a decision in the missing-plugins notice keeps its row with what happened, and Continue closes it ([ef7cb80](https://github.com/freegroup/CncCraft/commit/ef7cb80899d1ef22c138a0f9450f6ec9e0907346))
* done notes draw their tick (shared done_note widget), the font has none ([2c53ce9](https://github.com/freegroup/CncCraft/commit/2c53ce926cd50d3864d9f764bc3a4f762f5c6393))
* the done mark in the missing-plugins notice is drawn, the font has no tick ([da3b0ce](https://github.com/freegroup/CncCraft/commit/da3b0cec12534cc81d15bb99014dbd2e86d454b0))
* the missing-plugins notice decides plugin by plugin: load it, turn its objects into polygons or remove them ([86dc2e1](https://github.com/freegroup/CncCraft/commit/86dc2e1d28659c2d85a45fbd76876101c6a6572a))
* the missing-plugins notice explains what plugins do and what turning into polygons costs ([b0f0057](https://github.com/freegroup/CncCraft/commit/b0f0057bfb0190fef36e982e4dd9b0c5fae19a4b))

# [2.19.0](https://github.com/freegroup/CncCraft/compare/v2.18.1...v2.19.0) (2026-12-08)


### Bug Fixes

* shapes of a missing plugin become ordinary shapes on load, and a notice names the missing plugins ([ecffd9e](https://github.com/freegroup/CncCraft/commit/ecffd9e4c5315c5915801507177d376c91981082)), closes [#50](https://github.com/freegroup/CncCraft/issues/50)
* the missing-plugins notice says the document uses them and its shapes became polygons ([c36a88b](https://github.com/freegroup/CncCraft/commit/c36a88b38652aa4f6ec60473857d39a77e5669b9))


### Features

* a project with missing plugins looks them up in the gallery and can install them and open again ([926dd26](https://github.com/freegroup/CncCraft/commit/926dd26141d40dc1d403936d84c5e7abdfd3cadd))

## [2.18.1](https://github.com/freegroup/CncCraft/compare/v2.18.0...v2.18.1) (2026-12-08)


### Bug Fixes

* changing a tool's type sets the tip angle, pass depth and stepover that suit the new type ([a5cdc0c](https://github.com/freegroup/CncCraft/commit/a5cdc0c4ead91caa8c27bc574d0520498f1d812f))
* project files carry a format version; older ones are converted on load, newer ones are refused ([5206852](https://github.com/freegroup/CncCraft/commit/520685288e0ed91c73d53d8de9ba3a63313a9c2b)), closes [#63](https://github.com/freegroup/CncCraft/issues/63)
* the help menu and the plugin gallery link open the site in the language of the interface ([eb26e18](https://github.com/freegroup/CncCraft/commit/eb26e18443c72dcf642ecee6a231b65f86bcfe07)), closes [#75](https://github.com/freegroup/CncCraft/issues/75)

# [2.18.0](https://github.com/freegroup/CncCraft/compare/v2.17.0...v2.18.0) (2026-12-07)


### Bug Fixes

* a drill shows no stepover and no feed rate, its pass depth is the depth per peck ([f805ea8](https://github.com/freegroup/CncCraft/commit/f805ea8df5b6949d5937aacf7550d8cfcfedcfb1))
* a pocket with a V-bit clears the whole area out to the outline ([4c64fdc](https://github.com/freegroup/CncCraft/commit/4c64fdc62fa79a62e1f7f9e33625e890022e81c6)), closes [#26](https://github.com/freegroup/CncCraft/issues/26)
* Cmd+V pastes again when the system clipboard holds no text ([01c6230](https://github.com/freegroup/CncCraft/commit/01c62303a2f537c23f8144ec2b52b695af91071a))
* CncCraft no longer names Vectric Spark in the app, the help pages or the code ([7e3a242](https://github.com/freegroup/CncCraft/commit/7e3a24229e65eff393e06674cd0042467db73e60))
* Detach from plugin works on a shape of several outlines held by a pattern, offset or dimension ([528a006](https://github.com/freegroup/CncCraft/commit/528a00615fe83de3140010860718b2aa0c04102c))
* drilled holes show as discs of the drill diameter in the 2D G-code motion view ([3dd42c9](https://github.com/freegroup/CncCraft/commit/3dd42c924713143fb3adde23078b6f9acf20cbe2))
* drilling drills the centres of circles only ([e54806d](https://github.com/freegroup/CncCraft/commit/e54806d5b75bc3aff9c01b1d78d5761f2cfef1fa)), closes [#25](https://github.com/freegroup/CncCraft/issues/25)
* Help ▸ About CncCraft opens the About window, which no menu reached before ([bd69b3a](https://github.com/freegroup/CncCraft/commit/bd69b3ac6f27e94288fadaa4e40c7057902f5830)), closes [#74](https://github.com/freegroup/CncCraft/issues/74)
* no key reaches the drawing while a dialog is open, and Esc closes the dialog on top ([55ca266](https://github.com/freegroup/CncCraft/commit/55ca2669360add1b7a41ae938935abaa0bacf91f)), closes [#81](https://github.com/freegroup/CncCraft/issues/81) [#12](https://github.com/freegroup/CncCraft/issues/12)
* only a project that no longer exists leaves the recent list, and a window says why opening failed ([b430b2e](https://github.com/freegroup/CncCraft/commit/b430b2e0b2eb4901a75272312f621c47a9652f94)), closes [#64](https://github.com/freegroup/CncCraft/issues/64)
* only the top dialog of a stack can be used, the ones below are greyed out ([63a559d](https://github.com/freegroup/CncCraft/commit/63a559d910c1a99ace08eda96f1489138e0a4ff0))
* reloading an import keeps a turned or mirrored shape turned or mirrored instead of stretching it ([d6cf3a0](https://github.com/freegroup/CncCraft/commit/d6cf3a0958dd4bd3192a1fab8106e680befaac85)), closes [#60](https://github.com/freegroup/CncCraft/issues/60)
* T picks the trim tool, as its tooltip and the shortcut help promise ([8435877](https://github.com/freegroup/CncCraft/commit/843587797bc73eb0b1badbb283e9596770069ef2)), closes [#72](https://github.com/freegroup/CncCraft/issues/72)
* the drawing stays clickable behind the toolpath form, which picks the select tool ([2e2a96c](https://github.com/freegroup/CncCraft/commit/2e2a96c37e2d66ac9354547604d284e6889837e7))
* the tool manager opened from a toolpath form stays in front of it ([437447c](https://github.com/freegroup/CncCraft/commit/437447c62ba1604a2eb5fcb296675310920693d0))
* the toolpath panel's export button is called G-Code… so it is no longer confused with the drawing export ([7b44dea](https://github.com/freegroup/CncCraft/commit/7b44dea119dfc5a96f8c47eb3411cf8c0bc47a05)), closes [#77](https://github.com/freegroup/CncCraft/issues/77)
* with a start depth the first pass no longer rapids into uncut material ([d68e758](https://github.com/freegroup/CncCraft/commit/d68e758bdaed955793db2ab90f02ed31db7cf3ad)), closes [#28](https://github.com/freegroup/CncCraft/issues/28)


### Features

* hovering a toolpath in the list also highlights its outlines in the 2D drawing ([5951a8b](https://github.com/freegroup/CncCraft/commit/5951a8bc938aba1ad038b0f4fd2bd4574984f4a3))
* hovering a toolpath in the list draws the outlines it cuts on the 3D preview ([b35d849](https://github.com/freegroup/CncCraft/commit/b35d84933ba351a1a2a41d92453a10f25b334c14))
* with a toolpath form open a click in the drawing takes a shape in or out ([2c9c45d](https://github.com/freegroup/CncCraft/commit/2c9c45d02442ca42e6db02573d995935f28814a6))

# [2.17.0](https://github.com/freegroup/CncCraft/compare/v2.16.0...v2.17.0) (2026-12-07)


### Features

* the update check at start-up can be turned off in the update window ([54b4756](https://github.com/freegroup/CncCraft/commit/54b47566457fd31674a7c6c2430d66d55af9ebd8)), closes [#137](https://github.com/freegroup/CncCraft/issues/137)

# [2.16.0](https://github.com/freegroup/CncCraft/compare/v2.15.0...v2.16.0) (2026-12-07)


### Bug Fixes

* an imported plugin is saved at once under its own name ([1ce64d2](https://github.com/freegroup/CncCraft/commit/1ce64d211b6ff2349424c886d3997cf917e1c22e))
* drop the Slot plugin from the gallery, the program has slots of its own ([6f842e9](https://github.com/freegroup/CncCraft/commit/6f842e945caafcce9633c63d2c0e9beffdcb6e80))
* the plugin import takes the place of the plugin window's contents, so it moves and resizes with it ([f891a87](https://github.com/freegroup/CncCraft/commit/f891a87d82e8085310e966dcb1b690023430ed86))
* the plugin import's Back button sits at the bottom right like in every dialog, without the missing arrow glyph ([f5e8962](https://github.com/freegroup/CncCraft/commit/f5e8962b0745fc3dffd2c339f074e36552845c22))
* the plugin window has just Close and Save, Save saves and closes ([33b70d2](https://github.com/freegroup/CncCraft/commit/33b70d208420b19e6bd13773b6f0affc3f28e554))
* the plugin window offers only Close when nothing changed, and Save closes it ([98c0024](https://github.com/freegroup/CncCraft/commit/98c0024db937a545924a4c5acbd37ebd4df6f45a))


### Features

* the plugin import shows a large preview of each plugin beside its name and help ([0cae123](https://github.com/freegroup/CncCraft/commit/0cae123cf61735af68250b62f745d2cfffb431ab))

# [2.15.0](https://github.com/freegroup/CncCraft/compare/v2.14.0...v2.15.0) (2026-12-06)


### Features

* import plugins from the online gallery in the plugin window ([d68daa1](https://github.com/freegroup/CncCraft/commit/d68daa1698fb81498c5ccc298ee105b4f35e39de))

# [2.14.0](https://github.com/freegroup/CncCraft/compare/v2.13.0...v2.14.0) (2026-12-06)


### Bug Fixes

* drop the 2020 cross-section from the plugin gallery, it suits 3D printing rather than milling ([c7a297e](https://github.com/freegroup/CncCraft/commit/c7a297e65325fbf7b86f3359ecc9d2bb7a3d8ad8))
* gallery slots use cad.slot with exact round ends, Claudia's X gets exact round arm ends ([f3e2425](https://github.com/freegroup/CncCraft/commit/f3e24259434f204c615105dbef5d9665b2ca2da1))


### Features

* Aluprofil category in the plugin gallery, with the end face of a 2020 extrusion ([637eaba](https://github.com/freegroup/CncCraft/commit/637eabac1e6e320b32ef42b709df9cc62f934277))
* Stirnplatte in the plugin gallery, an end plate with M5 holes on the 20 mm core grid ([0f6350a](https://github.com/freegroup/CncCraft/commit/0f6350a22430b181af9862e310ef17777446f987))

# [2.13.0](https://github.com/freegroup/CncCraft/compare/v2.12.0...v2.13.0) (2026-12-06)


### Bug Fixes

* NEMA mounts default to 3 mm slots ([e55d327](https://github.com/freegroup/CncCraft/commit/e55d327c1f43f1ec9f1c817984187d2077e5daca))
* NEMA mounts draw only the openings, without motor outline or plate ([1e67134](https://github.com/freegroup/CncCraft/commit/1e671344990e9ab2874268b158423095d0830e58))
* Windrad groups its holes as pluses with four pinwheel slots each, as in the original ([ac03435](https://github.com/freegroup/CncCraft/commit/ac0343551f9eb6fc2441893c791d60e31c2fe7dd))


### Features

* Bone in the plugin gallery, interlocking bones of two round ends and a slim waist ([769ab98](https://github.com/freegroup/CncCraft/commit/769ab98c95f6f9f71f82849e2004e1161ab9f2ee))
* cad.slot lets plugins draw the program's own slot, used by the NEMA mounts ([4c2013e](https://github.com/freegroup/CncCraft/commit/4c2013e499151d70200cf4b68f43de9e4a875b3a))
* Motor Mount category in the plugin gallery, with a NEMA stepper mount with clearance and tension slots ([86f3040](https://github.com/freegroup/CncCraft/commit/86f3040b90172a0386c63ae34c5dbaf4559def51))
* one plugin per NEMA motor size in the Motor Mount category ([ab94ba2](https://github.com/freegroup/CncCraft/commit/ab94ba28e6cdd7316b1fd9496d69758629efb459))
* Windrad in the plugin gallery, slots laid like a pinwheel around round holes ([da1d213](https://github.com/freegroup/CncCraft/commit/da1d2136f825f7b953a005d9f267d00726e628ea))

# [2.12.0](https://github.com/freegroup/CncCraft/compare/v2.11.0...v2.12.0) (2026-12-06)


### Bug Fixes

* Dieter Spiral starts at 30 mm, so the default inner diameter always leaves room ([ec21076](https://github.com/freegroup/CncCraft/commit/ec21076f520e8aeaf08ab8164d6c7526d082fa42))
* Dieter Spiral's default spacing is 3 mm, a web a 3 mm cutter leaves standing ([02535a8](https://github.com/freegroup/CncCraft/commit/02535a8a37617c4016f54c8551b85fe9e20dd73f))
* Dieter Spiral's defaults suit a 3 mm cutter, and no hole comes out below the small hole ([f1988dc](https://github.com/freegroup/CncCraft/commit/f1988dc9dda4ea15971739c3389da788abccf7fa))
* the six-fold ring pattern is called Boom, after the boom box ([3ea8c7d](https://github.com/freegroup/CncCraft/commit/3ea8c7d9d45d3aa5f5cfd57f0ba2c016f800c40b))


### Features

* a sunflower in the plugin gallery, holes at the golden angle shrinking towards the edge ([57a6986](https://github.com/freegroup/CncCraft/commit/57a6986dadc1466e3161f7bdcc127429da055aed))
* Calculus in the plugin gallery, a rectangular field of columns of horizontal slots ([b123f4a](https://github.com/freegroup/CncCraft/commit/b123f4ad799b6ff773699f67e790ee0636c3bec2))
* Claudia in the plugin gallery, a fixed motif of dots, slanted slots and an X ([83fda0d](https://github.com/freegroup/CncCraft/commit/83fda0d8c3706d8f771a51a769442ec8e7c2b9bf))
* Dense in the plugin gallery, diagonal bars growing from thin to thick ([92a3ba7](https://github.com/freegroup/CncCraft/commit/92a3ba799ce75eeade59cec2867adc5227aa6e63))
* Dieter Spiral in the plugin gallery, holes on a spiral growing from small to big ([1bc4640](https://github.com/freegroup/CncCraft/commit/1bc4640222ae89dee988050279b2e05d4c31ccd0))
* Dieter Spiral takes a spacing, the least distance from hole edge to hole edge ([a131829](https://github.com/freegroup/CncCraft/commit/a1318295f8af8920ff26df09a32a2bbd09668f0b))
* Donut in the plugin gallery, a halftone ring of holes on a square grid ([9da081b](https://github.com/freegroup/CncCraft/commit/9da081ba9c5fa932fa980914c70729903f60672f))
* Morse in the plugin gallery, slanted rows of slots broken at random ([0b9a738](https://github.com/freegroup/CncCraft/commit/0b9a738fa451fe0e5b0c48d66cf9f099e20df688))
* the sunflower gives way to Blüte, holes in rings with a six-fold symmetry ([246d05b](https://github.com/freegroup/CncCraft/commit/246d05bac40189f9b0c0d2c547506e014dbe0b40))

# [2.11.0](https://github.com/freegroup/CncCraft/compare/v2.10.1...v2.11.0) (2026-12-06)


### Bug Fixes

* the Dieter Rams pattern keeps the straight cross through the middle ([dc4a866](https://github.com/freegroup/CncCraft/commit/dc4a86615eafb8950fca6e8238dc425695a1c593))
* the Dieter Rams plugin file is called rahms_dot_pattern.js ([b6114bf](https://github.com/freegroup/CncCraft/commit/b6114bfbe67e5c89c68302e2ac7bbfecd3ba8ee2))
* the Dieter Rams plugin is called Dieter Dots (dieter_dots.js) ([87cfd87](https://github.com/freegroup/CncCraft/commit/87cfd879237702c12672899f1729c36d9620ec67))
* the help of Dieter Strip says the slot width is the least width ([53b93d8](https://github.com/freegroup/CncCraft/commit/53b93d8dacbb7016f59346efbd2ec3ea8f485018))


### Features

* a speaker grille in the plugin gallery, holes in rings all equally far apart ([52b88d8](https://github.com/freegroup/CncCraft/commit/52b88d887f62832d16f9b7d7fa5d3ca423e20324))
* Dieter Strip fits slot width and rows to the diameter, keeping the original's proportions ([f5d0277](https://github.com/freegroup/CncCraft/commit/f5d02774149a7e473aa616272f828a92f31c415d))
* Dieter Strip in the plugin gallery, horizontal slots in a circle split down the middle ([9d8c6b7](https://github.com/freegroup/CncCraft/commit/9d8c6b7538198e510ec80fc67477a8284ebc7c8a))
* Dieter Strip keeps the shortest pair 6.8 slot widths long, as in the original ([ce91463](https://github.com/freegroup/CncCraft/commit/ce91463cbb11115353fbb9281bc1f2a6e26e9842))
* the Dieter Rams plugin draws only its rings of holes: rings, spacing and hole size ([eb803f1](https://github.com/freegroup/CncCraft/commit/eb803f1d46c7299bd35b410edb3e9469af8eb8b0))
* the Dieter Rams plugin works out rings and spacing from the outer diameter and the hole size ([69cbbad](https://github.com/freegroup/CncCraft/commit/69cbbade1591159fb7baf49bb3d4d41b6a1c4a4a))
* the speaker grille becomes the Dieter Rams plugin, with rings, offset or grid ([9c7a515](https://github.com/freegroup/CncCraft/commit/9c7a515bbc78f6678bb404a7292819011c7da095))

## [2.10.1](https://github.com/freegroup/CncCraft/compare/v2.10.0...v2.10.1) (2026-12-06)


### Bug Fixes

* the plate offers only its four edges for a dimension, no corners or middle ([142bcf5](https://github.com/freegroup/CncCraft/commit/142bcf508ce38d6c9cee5be1abb68d2fb92b8a9e))

# [2.10.0](https://github.com/freegroup/CncCraft/compare/v2.9.0...v2.10.0) (2026-12-05)


### Bug Fixes

* a circular pattern centre on the plate's middle is picked for a dimension, not the plate's middle ([14ed87e](https://github.com/freegroup/CncCraft/commit/14ed87e272f676920aeab5d1c4ec75408ac5cf60))
* a circular pattern's centre dragged snaps onto a guide crossing or a shape's middle and follows it from then on ([184fbde](https://github.com/freegroup/CncCraft/commit/184fbde9a07aab5189dd64a729f2c33e25fa12df))
* a circular pattern's centre on guides or a shape can be dimensioned too; the distance frees it and holds it ([90321d5](https://github.com/freegroup/CncCraft/commit/90321d576ac0f2ffe4330a88cd5b944898885d05))
* a distance shows its value while it, its shapes, a pattern it measures from or any shape of that pattern is chosen ([1536d54](https://github.com/freegroup/CncCraft/commit/1536d5490cf846922c880b3ba9e651029c54d57f))
* a guide a circular pattern's source also hangs on moves the pattern once instead of changing its radius ([5fcd0bf](https://github.com/freegroup/CncCraft/commit/5fcd0bfdce8637d73af1f56688bad9d82385e72f))
* a press that changes nothing no longer clears redo ([612d354](https://github.com/freegroup/CncCraft/commit/612d354913066acd11189e7906dc3819e3215a01))
* a second click on a selected polyline or spline turns it to rotating ([e8c3c54](https://github.com/freegroup/CncCraft/commit/e8c3c5466c2d222856de89c9a8bb4610cb6f5746))
* an open file window blocks the app, and the export never writes changed toolpaths ([a2cbcb6](https://github.com/freegroup/CncCraft/commit/a2cbcb67554488d46faf132778719ac5a0e8fc30))
* connect and blend take the line end in reach and show it before each click ([2459265](https://github.com/freegroup/CncCraft/commit/245926535ab7b5342ca5b6cf7867dcfc23152f75))
* deleting a constraint can be undone ([e36c7b5](https://github.com/freegroup/CncCraft/commit/e36c7b5a298b0c8ebaee5d382691a5f8ae115ebf))
* every self-test stage runs alone on a clean sheet ([0b2b9af](https://github.com/freegroup/CncCraft/commit/0b2b9af21ecd77f86db76616355a3df3aa9f68b7))
* holding a constraint symbol no longer shows a progress bar that opens nothing ([608548e](https://github.com/freegroup/CncCraft/commit/608548e929b7ca9f97e4657026fc0e4e65ce2de3))
* moving a circular pattern's centre takes its source along, so the whole pattern moves and keeps its radius ([fca0dcf](https://github.com/freegroup/CncCraft/commit/fca0dcfe025d506897bb674bc4e7f4f1e99fca12))
* moving a dimension can be undone ([513979d](https://github.com/freegroup/CncCraft/commit/513979deab3eb95a04020132629b9ffb4a232c3d))
* no stale snap mark stands as a second point while dimensioning ([71f7358](https://github.com/freegroup/CncCraft/commit/71f7358730995360e09d71ee936d977e5efa458f))
* offsets and patterns follow a renamed or removed variable ([c0d3284](https://github.com/freegroup/CncCraft/commit/c0d3284eadbc1af5ca95b22a375836b8b53e559c))
* showing the grid no longer snaps to it; snapping to the grid is its own switch ([82dcd16](https://github.com/freegroup/CncCraft/commit/82dcd1624a938379f815a38e4104e52b35b6a79f))
* the self-test checks that a free circular pattern centre holds a y and an x distance and takes the source along ([342eb01](https://github.com/freegroup/CncCraft/commit/342eb01e62465209b1168fbebc1aca2171659e57))
* Unlink pattern in Properties works: a press outside the drawing no longer unchooses the pattern before the button's click ([af7b1af](https://github.com/freegroup/CncCraft/commit/af7b1afda8c06eb4bb3d66fdbb692c408a4d6ba7))


### Features

* a circular pattern's centre can be dimensioned with D; a free one moves to the value and takes the pattern along ([ce142f3](https://github.com/freegroup/CncCraft/commit/ce142f38cd29ac16d7b62b413a351238da93f628))
* a pattern's marker is chosen like a constraint and Del removes the pattern but keeps its shape ([f00208f](https://github.com/freegroup/CncCraft/commit/f00208fc4eec8f6aa30b9ddbd81bc65503df2786))
* a pattern's values are changed under Properties instead of a dialog, live and undoable ([d24b97f](https://github.com/freegroup/CncCraft/commit/d24b97fccfa2b1b8d2aaad8ceb360ef7bb93d06a))
* a selected open spline shows its points to drag, like a polyline ([5d71889](https://github.com/freegroup/CncCraft/commit/5d718899fca0cc5e5c1c854ee1a3d7b47686b0d1))
* a typed width or height no longer stops a shape from turning ([e69cde9](https://github.com/freegroup/CncCraft/commit/e69cde9b48e2070450f0d9317d90ef423fe6f28a))
* blend two line ends with a soft curve ([3ac56ce](https://github.com/freegroup/CncCraft/commit/3ac56ce83b566310920374e37bbfe645e6b5a4f1))
* chamfer a corner ([d39f493](https://github.com/freegroup/CncCraft/commit/d39f493662682b734d708972db13123334838236))
* circular pattern round a shape, a guide crossing or a free centre ([597abcc](https://github.com/freegroup/CncCraft/commit/597abcc6562619d78f40e4d9c75e5936cf5086d7))
* clearer icons for offset, level/upright, pattern, point on line and trim ([ffd025f](https://github.com/freegroup/CncCraft/commit/ffd025f81c7d22816c0fa7e9d798f3e8166e5527))
* dimension from a construction line ([c65e142](https://github.com/freegroup/CncCraft/commit/c65e142151e99bbb53fcd07be99de6a9a394eaed))
* fix a point so it stays where it is ([0ef71e4](https://github.com/freegroup/CncCraft/commit/0ef71e40032c1cd749cacdc4fd8318f2fe7ffe5d))
* line shapes up on their left, right, top or bottom edges ([7b1ffeb](https://github.com/freegroup/CncCraft/commit/7b1ffeb4723143580b70fd37b8f2cfda91a2a9d3))
* pressing D, H, K or T again stays in the mode; S or Esc leave it ([bc0cf5b](https://github.com/freegroup/CncCraft/commit/bc0cf5b35d6c64ed1c7cefb605319d76670c3de3))

# [2.9.0](https://github.com/freegroup/CncCraft/compare/v2.8.0...v2.9.0) (2026-12-04)


### Bug Fixes

* clicking a selected shape again shows the rotate handles ([0830a9d](https://github.com/freegroup/CncCraft/commit/0830a9ddcb4254bfb9bfe2b4b443c626591f6ae2))
* dragging a value in the properties panel is one undo step ([5f0f050](https://github.com/freegroup/CncCraft/commit/5f0f05080ac0af7a24b640b6ba1a2151fc8c4613))
* every change to the document can be undone on its own ([c5029ad](https://github.com/freegroup/CncCraft/commit/c5029adb5d695e79d30155d49e0a9d288f4d2fb6))
* loading the example no longer keeps the previous project's file ([5b0652d](https://github.com/freegroup/CncCraft/commit/5b0652d7a288c020be8edd3eb3f064198d0cbab8))


### Features

* rotate shapes a quarter turn with two new tools ([bfd1b9d](https://github.com/freegroup/CncCraft/commit/bfd1b9d2e33e511f0d7dfcd75d6439f96de1e9b2))
* rotate with one handle above the shape and type its whole angle ([51038ca](https://github.com/freegroup/CncCraft/commit/51038ca7a5d9c3d20a2759e683f8f2be01b03c25))
* the properties panel no longer shows a shape's point count ([5f3d47c](https://github.com/freegroup/CncCraft/commit/5f3d47c4eabdda79d9a6c8b505faefa1179e183f))
* the rotate handle keeps its place and angle, and a constraint that holds the angle locks it ([4eef1cc](https://github.com/freegroup/CncCraft/commit/4eef1ccd38366b79f84992273ca3f3dd84155b57))

# [2.8.0](https://github.com/freegroup/CncCraft/compare/v2.7.1...v2.8.0) (2026-12-04)


### Bug Fixes

* ending, stopping or closing a script leaves the workspace clean ([2af5e62](https://github.com/freegroup/CncCraft/commit/2af5e62231a7e3b684d0e9ff448e76dd2e9f2378))


### Features

* record the whole screen with recording_start area=screen ([49351e9](https://github.com/freegroup/CncCraft/commit/49351e9cc32a430208aef5eaa886fa5eebc2defb))

## [2.7.1](https://github.com/freegroup/CncCraft/compare/v2.7.0...v2.7.1) (2026-12-02)


### Bug Fixes

* the playground's board tab is called Workpiece (Werkstück), as in the program ([73f9e85](https://github.com/freegroup/CncCraft/commit/73f9e857404e478c5ea1f44ce0476f8889a7e559))

# [2.7.0](https://github.com/freegroup/CncCraft/compare/v2.6.0...v2.7.0) (2026-12-02)


### Features

* a honeycomb area in the plugin gallery, and gallery files join by themselves ([93dd174](https://github.com/freegroup/CncCraft/commit/93dd1745246ac2f669a35dd12a3da117b8678363))

# [2.6.0](https://github.com/freegroup/CncCraft/compare/v2.5.1...v2.6.0) (2026-12-02)


### Bug Fixes

* a choice lists its options in the plugin's order, and long field labels stay left-aligned ([4986665](https://github.com/freegroup/CncCraft/commit/4986665b4b2b9493fb3fe3be042967d8de22e3d2))
* a plugin's fields fit the properties panel whatever their labels ([03de3d2](https://github.com/freegroup/CncCraft/commit/03de3d2dfa04c6aeb8152d25b5c5a70844eabec3))


### Features

* agent.md, a guide for AI assistants that write plugins ([8ac230e](https://github.com/freegroup/CncCraft/commit/8ac230e4519ffaa9a2bfafebedc8927e4b41ece9))

## [2.5.1](https://github.com/freegroup/CncCraft/compare/v2.5.0...v2.5.1) (2026-12-02)


### Bug Fixes

* remove the MCP server; scripts hand their commands to the app directly ([616f4e9](https://github.com/freegroup/CncCraft/commit/616f4e996f0693a4137bcbafe587cca48c9ee506))

# [2.5.0](https://github.com/freegroup/CncCraft/compare/v2.4.0...v2.5.0) (2026-12-02)


### Bug Fixes

* call the unlink button Detach from plugin in English ([85ef288](https://github.com/freegroup/CncCraft/commit/85ef288f9dc6daf8550d4f6137e21073bd3f99e9))
* every tooltip is the program's own, with a header, never egui's plain one ([1d45313](https://github.com/freegroup/CncCraft/commit/1d453137211e812a264edd41a1f8470e914abf80))
* no Edit plugin button in the properties panel ([6fdb98a](https://github.com/freegroup/CncCraft/commit/6fdb98a6a3042825521a689fe6bcdd8584888697))
* the delete question in the plugin list fits its words, and the list is wider ([68c75ec](https://github.com/freegroup/CncCraft/commit/68c75ecd45ad7571d7123030629ebed98fb4f074))
* the palette follows the plugin folder also with the plugin window closed ([17d0e6d](https://github.com/freegroup/CncCraft/commit/17d0e6d45335ad310a2f618378b0584e445a1ff9))
* the plugin buttons in the properties panel sit below the values, one under the other ([a5785f8](https://github.com/freegroup/CncCraft/commit/a5785f8b745d767b5add2d749baf85f39658ff9e))
* the unlink button explains itself in a proper tooltip ([7d12c6a](https://github.com/freegroup/CncCraft/commit/7d12c6a55f05abdffcf9d4c08e3c6fd8673051e6))


### Features

* a link to the plugin gallery and help in the plugin window ([f4f5365](https://github.com/freegroup/CncCraft/commit/f4f53650018d87ebce1a49c68952cc206ca5c625))
* ship only the gear plugin with the program ([2116a80](https://github.com/freegroup/CncCraft/commit/2116a8066b56746366bc52c3898ddca5561894f2))

# [2.4.0](https://github.com/freegroup/CncCraft/compare/v2.3.0...v2.4.0) (2026-12-02)


### Features

* a full-window plugin playground with a console, and the gallery on the start pages ([d4f1632](https://github.com/freegroup/CncCraft/commit/d4f16323bfb7772c11bec3c81111e7d68c499cb0))
* a Plugins entry in the website's top menu ([5aab975](https://github.com/freegroup/CncCraft/commit/5aab975320e2c32c3929f913bc09b3900699e1ed))
* a slim plugin banner on the help home instead of the live previews ([0aa93b1](https://github.com/freegroup/CncCraft/commit/0aa93b1e7ebaa4c726ba0eb10ecaae2bb62a8562))

# [2.3.0](https://github.com/freegroup/CncCraft/compare/v2.2.0...v2.3.0) (2026-12-02)


### Bug Fixes

* draw a straight piece of a curve as one line ([4e90250](https://github.com/freegroup/CncCraft/commit/4e90250049dabdcd1e69737353bbc5b97ce78335))


### Features

* a plugin gallery and a playground on the website ([a77c182](https://github.com/freegroup/CncCraft/commit/a77c182328bd2c466503f94908206791e0552257))
* add the plugins of the website's gallery ([535524b](https://github.com/freegroup/CncCraft/commit/535524bed5ff75beddc5503ed3d88fa953a6a52f))

# [2.2.0](https://github.com/freegroup/CncCraft/compare/v2.1.0...v2.2.0) (2026-12-02)


### Bug Fixes

* keep a poured text from being mirrored, and turn it into curves as it is poured ([51febe7](https://github.com/freegroup/CncCraft/commit/51febe75787abb6be4d8613b9362eb801d1a6061))
* keep a resized text a text ([25b976f](https://github.com/freegroup/CncCraft/commit/25b976f0a2c6b3bfc1bbb3fc959d9023c8fcb0a0))
* keep any text from being mirrored ([d2192a4](https://github.com/freegroup/CncCraft/commit/d2192a423ed07e68de66637af527d235be1a62db))
* open the file windows outside the frame, so macOS does not stop the program ([a45691c](https://github.com/freegroup/CncCraft/commit/a45691cb9deea2d2406544e14c01fcb919679850))
* reload an import where it was moved, as big as it was made, with what holds it ([78398c8](https://github.com/freegroup/CncCraft/commit/78398c804c4a1730f0c9ced33931a3db60ea936f))


### Features

* bring an import into the middle of the view, an SVG made to fit it ([2365a5d](https://github.com/freegroup/CncCraft/commit/2365a5d725cea062ad68a5ef8e2a019311cd5152))
* give a text resize handles at its corners only ([b5dcc16](https://github.com/freegroup/CncCraft/commit/b5dcc169822ede35614d6044e025907ce72aecfd))
* give DXF and SVG import a button each ([bfbfeda](https://github.com/freegroup/CncCraft/commit/bfbfedace71da4e14520a4199d1425e946d3e283))
* give the click tools cursors of their own ([0e04442](https://github.com/freegroup/CncCraft/commit/0e04442d3535d1071a950d7ee60aa96ef773da79))
* give the offset tool a cursor of its own ([a2a61a5](https://github.com/freegroup/CncCraft/commit/a2a61a5dab956f5c2099356ecd68885390a37f03))
* import SVG drawings ([2540c75](https://github.com/freegroup/CncCraft/commit/2540c75088143140cdb9d5750bdc5e16ec615a0a))
* make the operations on one object tools you click with ([e6b6297](https://github.com/freegroup/CncCraft/commit/e6b62971043d3e35a4d75cab8b6ac2797276b019))
* order the tool column by what the tools are for, with lines between ([bf25eb7](https://github.com/freegroup/CncCraft/commit/bf25eb7ff6d8c5f85866cc6a0a21c1ba9a75c466))
* reload an import from its properties instead of a right-click menu ([1d00d8f](https://github.com/freegroup/CncCraft/commit/1d00d8fc64d1508dd205c7fac832295d1fbed593))
* show a group's position and size in the properties ([d153282](https://github.com/freegroup/CncCraft/commit/d153282e8f21061685fd62d728682c3600f23aea))
* tell with a toast that an import was reloaded ([4b7acb9](https://github.com/freegroup/CncCraft/commit/4b7acb9fe633bab695ca0fda44266eac74605492))
* undo and redo the whole document, and tell listeners of each change ([ecbc820](https://github.com/freegroup/CncCraft/commit/ecbc820a53028e3b28a19afce1993ac3f565db87))

# [2.1.0](https://github.com/freegroup/CncCraft/compare/v2.0.0...v2.1.0) (2026-12-02)


### Features

* give each construction line a GUID instead of a count ([6960348](https://github.com/freegroup/CncCraft/commit/6960348da89544be0f1cc9875fc375d8c6864c6a))
* give every shape and group a GUID instead of a number ([3a3bff4](https://github.com/freegroup/CncCraft/commit/3a3bff4ba4b1c9e160a189b185b3c027c7615fdb))
* make the document the one place for what is saved and undone ([bef43a1](https://github.com/freegroup/CncCraft/commit/bef43a12cbdd37ad7a821fbe70a4fe1ba6e0cb5a))

# [2.0.0](https://github.com/freegroup/CncCraft/compare/v1.40.6...v2.0.0) (2026-12-02)


* feat!: load shape plugins and draw their outlines ([a7f9b06](https://github.com/freegroup/CncCraft/commit/a7f9b0649c64063565760858446bc722844b2f46))


### Bug Fixes

* choose outlines with the mouse only ([4328487](https://github.com/freegroup/CncCraft/commit/432848749b29f6cb9d8ebb0dfff9a90974b9b65f))
* gather the document in one structure without a window ([698e818](https://github.com/freegroup/CncCraft/commit/698e8183ecf2c98271af92a677cd1626c96779e3))
* give every icon its own file ([ea27a12](https://github.com/freegroup/CncCraft/commit/ea27a127f2c672cf3d92933e25a03628d02cdcb1))
* keep the list of plugins still under the pointer ([1a1a71b](https://github.com/freegroup/CncCraft/commit/1a1a71b1d086213b37328eb67d10ffd200602fc2))
* keep the two ways of V-carving in files of their own ([6167da0](https://github.com/freegroup/CncCraft/commit/6167da017d68f6dd9eb1cab558205b77038c2535))
* lay the list of plugins out properly ([14cb791](https://github.com/freegroup/CncCraft/commit/14cb791969cfd4f799473c797e6578093d992d05))
* let a shape say itself that it can not be resized ([5f71731](https://github.com/freegroup/CncCraft/commit/5f71731f7b3e1464f651fe65fc6b8ed2876e5305))
* let the test of the plugin list set its theme itself ([09484cd](https://github.com/freegroup/CncCraft/commit/09484cdcfdd81455d70e025f6071769eb50ec49b))
* move layers, guides and patterns into cnc-core ([3db2ab9](https://github.com/freegroup/CncCraft/commit/3db2ab99e6704771d8c7457298af3a0abd975d46))
* move the window-free modules into the cnc-core crate ([cc58d36](https://github.com/freegroup/CncCraft/commit/cc58d36ad4d5716f3313856585506c72e9aedb89))
* name made-up tools the same in every language ([abdaf80](https://github.com/freegroup/CncCraft/commit/abdaf805c532c5f3652c52288b775ab3f186ee6d))
* name the icon files by theme ([9d7c56b](https://github.com/freegroup/CncCraft/commit/9d7c56b11a9ebbb257211b8ccc151c84ea921ba3))
* never leave a half-written project or G-code file ([83a06b8](https://github.com/freegroup/CncCraft/commit/83a06b8f2a47d0ba4c5bca7aa27b515f40164a37))
* put the plugins at the end of the tool column, behind a line ([47b897c](https://github.com/freegroup/CncCraft/commit/47b897c496b9ffa03ad6472f0641ee2bff949977))
* settle the document in the core, testable without a window ([82db248](https://github.com/freegroup/CncCraft/commit/82db248fec88315401815b998eb06f6258923a8f))
* treat all plugins alike ([369f964](https://github.com/freegroup/CncCraft/commit/369f96481f3bd977930099846ed56f8a4f61bff1))
* undo takes back the toolpaths a dissolved pattern gave its copies ([0551f00](https://github.com/freegroup/CncCraft/commit/0551f00807b746fbd006de39644f3e6406747b42))
* work out the same V-carve every time ([4291afe](https://github.com/freegroup/CncCraft/commit/4291afeae5bbdb0b79aa13e79de524ef7054ab8b))


### Features

* add a shape type for what plugins draw ([2572ce8](https://github.com/freegroup/CncCraft/commit/2572ce89ab7fc50f300397d38db5f2494268dfd0))
* choose single outlines of a plugin shape and mill just those ([36f0239](https://github.com/freegroup/CncCraft/commit/36f02399c1aa3e4f9f43453910edd19f54b1412a))
* drop the toolpaths menu ([161ea4c](https://github.com/freegroup/CncCraft/commit/161ea4c735c3b4f5318d3f769d796a0394e2ddba))
* edit plugins in a window of their own ([ec34d5d](https://github.com/freegroup/CncCraft/commit/ec34d5d74560ac45e7b4944370be7f02402e3bc4))
* embed a JavaScript engine for shape plugins ([851ec54](https://github.com/freegroup/CncCraft/commit/851ec548e333c9a59f800bdbeb01e4728f1052c0))
* free a plugin's shape from its plugin ([1dfa2ce](https://github.com/freegroup/CncCraft/commit/1dfa2ce8d8ed15f90299d7122627c2cc14bf1bed))
* keep the post-processors in a folder of the app, to import and export ([263593e](https://github.com/freegroup/CncCraft/commit/263593ed9cd8f27cac871383108a41f7fbd63986))
* place plugin shapes and edit their values ([6b454af](https://github.com/freegroup/CncCraft/commit/6b454af7c3920f8279b1446166a12b294b11cfab))
* save or cancel the changes in the plugin window ([98b9ff8](https://github.com/freegroup/CncCraft/commit/98b9ff8362b6971dcfc9ee9f6a0ccb4740a81227))
* start with four simple plugins ([5a541fe](https://github.com/freegroup/CncCraft/commit/5a541fe6acc072a31d137830f7c3f781cf68042a))


### BREAKING CHANGES

* CncCraft 2 begins the move to shape plugins; the document and the plugins are crates of their own.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>

## [1.40.6](https://github.com/freegroup/CncCraft/compare/v1.40.5...v1.40.6) (2026-12-01)


### Bug Fixes

* build exported files in one place ([6ba9a8e](https://github.com/freegroup/CncCraft/commit/6ba9a8eb0880badcb6d9272e488ec17344bf40da))
* carve in passes of the stepdown ([b9190ae](https://github.com/freegroup/CncCraft/commit/b9190ae42167d40fca07b1677eab04d2eecdcc35))
* decide the feed of a move in one place ([8b1a04f](https://github.com/freegroup/CncCraft/commit/8b1a04f4c1a565aa05c6d4e8b89e4c2d17bc05f3))
* do not plunge on slots shorter than their inner caps ([a210f39](https://github.com/freegroup/CncCraft/commit/a210f396623d0f36a58f1a3efaee910066c8b524))
* judge a V-carve by its stepdown again ([a8e363e](https://github.com/freegroup/CncCraft/commit/a8e363e729990764883ec52b4819da9e45706ef9))
* judge a V-carve by the depth it really cuts ([78429f3](https://github.com/freegroup/CncCraft/commit/78429f303e1c1bf1043bf06049d1124e1addc6bf))
* keep offset slots near the line at sharp corners ([e63d779](https://github.com/freegroup/CncCraft/commit/e63d77933922a3129d090ee3d093352448aa69c0))
* never start a job below the safe height ([4decb1c](https://github.com/freegroup/CncCraft/commit/4decb1ca27739cd829ee3f4a2aad7cdd8bc01aac))
* recalculate and export toolpaths from the settled document ([7b45d69](https://github.com/freegroup/CncCraft/commit/7b45d69a43523c7498cc9dec254a8162d8087949))
* remove a leftover debug dump from the band test ([b5ec090](https://github.com/freegroup/CncCraft/commit/b5ec090891c57b11ef83dab0a2ba58f4530ecd3b))
* remove the post-processor inch switch that nothing read ([dc8c364](https://github.com/freegroup/CncCraft/commit/dc8c364211f3fcc6a5ab0a07069ef62ba746f0e2))
* report toolpaths that are left out of the export ([3396cb4](https://github.com/freegroup/CncCraft/commit/3396cb4fb633ee5e23b28c79c1db6bff98faf5e1))
* stop endless recalculation for offset outlines on locked layers ([effbf5e](https://github.com/freegroup/CncCraft/commit/effbf5e9234cd70dfe22a4bbb8d87853fc71cc3b))
* survive a failing toolpath computation ([c3d4459](https://github.com/freegroup/CncCraft/commit/c3d445950d6db3810cd322959b8d91ad0a9a91b2))
* wait for the spindle before cutting with the GRBL post-processor ([0fd461e](https://github.com/freegroup/CncCraft/commit/0fd461eedc1feaa294be6e211bfed5d882744b4a))
* warn when holding tabs do not fit ([8264d20](https://github.com/freegroup/CncCraft/commit/8264d209da61e581a6dc4353213be753a008740a))
* write G-code files in plain ASCII ([ee43785](https://github.com/freegroup/CncCraft/commit/ee43785fa10798e359bd164f80353241dba24092))
* write inch coordinates with four decimals ([0da80ed](https://github.com/freegroup/CncCraft/commit/0da80ede2a48d8ace145f34db0b27b3fa58c5f03))

## [1.40.5](https://github.com/freegroup/CncCraft/compare/v1.40.4...v1.40.5) (2026-12-01)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([fbc1928](https://github.com/freegroup/CncCraft/commit/fbc1928a5a96a6b06b561a5bb217b4851e3df696))

## [1.40.4](https://github.com/freegroup/CncCraft/compare/v1.40.3...v1.40.4) (2026-12-01)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([ec1bd52](https://github.com/freegroup/CncCraft/commit/ec1bd526fd122dfcdfc433c66c3aafdaf08cc4f0))

## [1.40.3](https://github.com/freegroup/CncCraft/compare/v1.40.2...v1.40.3) (2026-12-01)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([408dd40](https://github.com/freegroup/CncCraft/commit/408dd40f90e30e661377af535453360cc3607e06))

## [1.40.2](https://github.com/freegroup/CncCraft/compare/v1.40.1...v1.40.2) (2026-12-01)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([a46e504](https://github.com/freegroup/CncCraft/commit/a46e5043054f859201f714e747b3e8a2f51ae375))

## [1.40.1](https://github.com/freegroup/CncCraft/compare/v1.40.0...v1.40.1) (2026-12-01)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([f17218f](https://github.com/freegroup/CncCraft/commit/f17218ffe9400d556ee19edbc9f17ad643b9736b))

# [1.40.0](https://github.com/freegroup/CncCraft/compare/v1.39.0...v1.40.0) (2026-11-30)


### Features

* dimension and toolbar_switch MCP tools, offset vector constraints, driven selection style, presenter hand-follow ([5fc0559](https://github.com/freegroup/CncCraft/commit/5fc05595f1e4e11175698c4a3dce731da018c711))

# [1.39.0](https://github.com/freegroup/CncCraft/compare/v1.38.0...v1.39.0) (2026-11-30)


### Features

* presenter teleprompter, camera avatar, and audio recording ([f4d4d63](https://github.com/freegroup/CncCraft/commit/f4d4d63541770436df88b2a262a0810c3caffb0c))

# [1.38.0](https://github.com/freegroup/CncCraft/compare/v1.37.0...v1.38.0) (2026-11-30)


### Features

* installed fonts, text poured into a shape, pocket hop-links ([119e002](https://github.com/freegroup/CncCraft/commit/119e002d72c811501a16daccf0a75e1e64382e34))

# [1.37.0](https://github.com/freegroup/CncCraft/compare/v1.36.0...v1.37.0) (2026-11-29)


### Features

* sharp recordings, platform video formats, early encoder-failure ([e6bb058](https://github.com/freegroup/CncCraft/commit/e6bb058e215ad0541e72a4c6fc48f9989036dade))

# [1.36.0](https://github.com/freegroup/CncCraft/compare/v1.35.0...v1.36.0) (2026-11-28)


### Features

* smart mover choice, solver robustness, weld-join, full constraint undo ([dbe56fb](https://github.com/freegroup/CncCraft/commit/dbe56fb89e8aa2c78e16ce3bf8a5dffbca4b1887))

# [1.35.0](https://github.com/freegroup/CncCraft/compare/v1.34.1...v1.35.0) (2026-11-28)


### Features

* Slot shape and Tangent constraint ([bedf0c2](https://github.com/freegroup/CncCraft/commit/bedf0c2330364be7cfb176d80458c0decc5a4821))

## [1.34.1](https://github.com/freegroup/CncCraft/compare/v1.34.0...v1.34.1) (2026-11-28)


### Bug Fixes

* split vector/trim.rs into a trim/ module ([c0a053b](https://github.com/freegroup/CncCraft/commit/c0a053b4493fefb7c9c32c1c2acdad16764694ea))

# [1.34.0](https://github.com/freegroup/CncCraft/compare/v1.33.0...v1.34.0) (2026-11-28)


### Features

* spline trimming (exact sub-splines) and polymorphic Form::trim ([549bdbe](https://github.com/freegroup/CncCraft/commit/549bdbe9ffd6d18f88129c07ed0dc647dd8711a2))

# [1.33.0](https://github.com/freegroup/CncCraft/compare/v1.32.0...v1.33.0) (2026-11-28)


### Features

* polyline editing (Fusion 360-style), OnLine constraint, exact arc trim ([d5dc4aa](https://github.com/freegroup/CncCraft/commit/d5dc4aaa079d4fa3a4689bfdb8ee33b59c898e05))

# [1.32.0](https://github.com/freegroup/CncCraft/compare/v1.31.0...v1.32.0) (2026-11-27)


### Features

* arc (Kreissegment) tool, edited via the new Eigenschaften panel ([351d8cd](https://github.com/freegroup/CncCraft/commit/351d8cd51a734efb2bf2d87da3cd8ccba119c819))

# [1.31.0](https://github.com/freegroup/CncCraft/compare/v1.30.1...v1.31.0) (2026-11-27)


### Bug Fixes

* keep rounded corners in milling regions ([890d588](https://github.com/freegroup/CncCraft/commit/890d5888bff2e028fe0492cef9c9868216279ca9))


### Features

* caption overlay for help screenshots via CNCCRAFT_CAPTION ([f11d0b7](https://github.com/freegroup/CncCraft/commit/f11d0b72c57aa3f7500697e26f644d7202842866))

## [1.30.1](https://github.com/freegroup/CncCraft/compare/v1.30.0...v1.30.1) (2026-11-27)


### Bug Fixes

* skip auto-fix for docs:/chore: commits and tolerate notes push failure ([1bd5024](https://github.com/freegroup/CncCraft/commit/1bd50241e4eadd3221068e5202f10f2812412241))

# [1.30.0](https://github.com/freegroup/CncCraft/compare/v1.29.0...v1.30.0) (2026-11-27)


### Features

* dimension gap between parallel lines and show G-code motion in 2D ([626179c](https://github.com/freegroup/CncCraft/commit/626179c8c0c1db9c4f948e277afe8ab743ac104c))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-27)


### Bug Fixes

* move paste/undo toolpath bookkeeping into CommandStack ([25626c5](https://github.com/freegroup/CncCraft/commit/25626c50d72331d27d024455141fc9ac1fb63db1))


### Features

* constrain line drawing to 45° steps when Shift is held ([e424451](https://github.com/freegroup/CncCraft/commit/e424451348195a38d2bbdccdbb32703a5df16b03))
* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))
* show version number next to app name on start page ([b9b2f7c](https://github.com/freegroup/CncCraft/commit/b9b2f7cc50eb6c76079c3282342cab57d585d1ba))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-27)


### Bug Fixes

* move paste/undo toolpath bookkeeping into CommandStack ([25626c5](https://github.com/freegroup/CncCraft/commit/25626c50d72331d27d024455141fc9ac1fb63db1))


### Features

* constrain line drawing to 45° steps when Shift is held ([e424451](https://github.com/freegroup/CncCraft/commit/e424451348195a38d2bbdccdbb32703a5df16b03))
* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))
* show version number next to app name on start page ([b9b2f7c](https://github.com/freegroup/CncCraft/commit/b9b2f7cc50eb6c76079c3282342cab57d585d1ba))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Bug Fixes

* move paste/undo toolpath bookkeeping into CommandStack ([25626c5](https://github.com/freegroup/CncCraft/commit/25626c50d72331d27d024455141fc9ac1fb63db1))


### Features

* constrain line drawing to 45° steps when Shift is held ([e424451](https://github.com/freegroup/CncCraft/commit/e424451348195a38d2bbdccdbb32703a5df16b03))
* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Features

* constrain line drawing to 45° steps when Shift is held ([e424451](https://github.com/freegroup/CncCraft/commit/e424451348195a38d2bbdccdbb32703a5df16b03))
* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Features

* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Features

* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Features

* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.29.0](https://github.com/freegroup/CncCraft/compare/v1.28.0...v1.29.0) (2026-11-26)


### Features

* MCP tool modules, scripting, recording, text overlay, agent scripts ([b5b09dd](https://github.com/freegroup/CncCraft/commit/b5b09ddd3aa784a558359db3e34115cb5389412e))

# [1.28.0](https://github.com/freegroup/CncCraft/compare/v1.27.0...v1.28.0) (2026-11-24)


### Features

* check for software updates and in-process MCP server ([d2563d6](https://github.com/freegroup/CncCraft/commit/d2563d699b34255cdd82008f8e4c9f8012d42eda)), closes [#1](https://github.com/freegroup/CncCraft/issues/1)

# [1.27.0](https://github.com/freegroup/CncCraft/compare/v1.26.0...v1.27.0) (2026-11-23)


### Features

* rectangular pattern tool (Vervielfältigen) ([3915f1d](https://github.com/freegroup/CncCraft/commit/3915f1d2e77076eedf67087ad27a47041fb06917))

# [1.26.0](https://github.com/freegroup/CncCraft/compare/v1.25.0...v1.26.0) (2026-11-23)


### Features

* value fields grow with their text ([bfea8e1](https://github.com/freegroup/CncCraft/commit/bfea8e1a0ed9f5f4a62569dff1e9b4c403f07dff))

# [1.25.0](https://github.com/freegroup/CncCraft/compare/v1.24.0...v1.25.0) (2026-11-23)


### Features

* shared number field for fillet radii, last job for new jobs ([d3cded1](https://github.com/freegroup/CncCraft/commit/d3cded1cf0e903a1fc6c96f2730d0774ef69d214))

# [1.24.0](https://github.com/freegroup/CncCraft/compare/v1.23.0...v1.24.0) (2026-11-23)


### Features

* guides placed by hand land on whole millimetres ([63f9427](https://github.com/freegroup/CncCraft/commit/63f9427cf5dc3756e161f723a55fee89a6c03c76))

# [1.23.0](https://github.com/freegroup/CncCraft/compare/v1.22.0...v1.23.0) (2026-11-22)


### Features

* lock for construction lines and a toast widget ([93be30e](https://github.com/freegroup/CncCraft/commit/93be30ef420f5d919e13a5ee3e3f471b952f7596))

# [1.22.0](https://github.com/freegroup/CncCraft/compare/v1.21.0...v1.22.0) (2026-11-22)


### Features

* interactive construction-line guides on the rulers ([b93903e](https://github.com/freegroup/CncCraft/commit/b93903e4e9abe0e719b3d24c6247e081465f9d51))

# [1.21.0](https://github.com/freegroup/CncCraft/compare/v1.20.0...v1.21.0) (2026-11-21)


### Features

* construction-line guides — model and project persistence ([0312436](https://github.com/freegroup/CncCraft/commit/0312436ed25cd9460d64064824237633964e5737))

# [1.20.0](https://github.com/freegroup/CncCraft/compare/v1.19.0...v1.20.0) (2026-11-21)


### Features

* open-recent menu and operation icon in the editor header ([334c7d0](https://github.com/freegroup/CncCraft/commit/334c7d0414c5bbeceae4d5ab6a754825eb594fbe))

# [1.19.0](https://github.com/freegroup/CncCraft/compare/v1.18.1...v1.19.0) (2026-11-21)


### Features

* material library with limits, 3D looks and a manager ([5d20190](https://github.com/freegroup/CncCraft/commit/5d2019015d5fe0e3f16121b8ce7b82400a6d6e43))

## [1.18.1](https://github.com/freegroup/CncCraft/compare/v1.18.0...v1.18.1) (2026-11-20)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([262058e](https://github.com/freegroup/CncCraft/commit/262058e1ec4d6eee8135bead33706ecb9dc2041a))

# [1.18.0](https://github.com/freegroup/CncCraft/compare/v1.17.0...v1.18.0) (2026-11-20)


### Features

* illustrative tooltip icons for toolpath options ([0752c1b](https://github.com/freegroup/CncCraft/commit/0752c1bbb99d9f67afde088005d6e3aa28013ed6))

# [1.17.0](https://github.com/freegroup/CncCraft/compare/v1.16.0...v1.17.0) (2026-11-20)


### Features

* command-stack undo/redo covering layers and toolpaths ([87c2166](https://github.com/freegroup/CncCraft/commit/87c216617bb0b9f1ea4835bc555b1dc79abe9789))

# [1.16.0](https://github.com/freegroup/CncCraft/compare/v1.15.0...v1.16.0) (2026-11-20)


### Features

* layer management — reorder, duplicate, merge, flatten, opacity ([7d5f075](https://github.com/freegroup/CncCraft/commit/7d5f0755662b30239c3001643172e33bf32b0eff))

# [1.15.0](https://github.com/freegroup/CncCraft/compare/v1.14.0...v1.15.0) (2026-11-20)


### Features

* tint layer selector with the active layer's colour ([93c65ee](https://github.com/freegroup/CncCraft/commit/93c65eef70a1c4285138929b8f1b01e2cdd7713d))

# [1.14.0](https://github.com/freegroup/CncCraft/compare/v1.13.1...v1.14.0) (2026-11-20)


### Features

* add reference image layers and slot toolpath strategy ([582fccd](https://github.com/freegroup/CncCraft/commit/582fccdeeb24c38c60d7d2de06822b72a1dd1d78))

## [1.13.1](https://github.com/freegroup/CncCraft/compare/v1.13.0...v1.13.1) (2026-11-18)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([22344a9](https://github.com/freegroup/CncCraft/commit/22344a98f0ed1653f1082253dc95857085abdc3d))

# [1.13.0](https://github.com/freegroup/CncCraft/compare/v1.12.0...v1.13.0) (2026-11-18)


### Bug Fixes

* rotate 3D view so the part follows the mouse like Fusion 360 ([5b7f2b6](https://github.com/freegroup/CncCraft/commit/5b7f2b6818503b8419056a9a6849749ea761b2a0))


### Features

* add reusable widgets module and 2D/3D slide toggle ([6e813e1](https://github.com/freegroup/CncCraft/commit/6e813e16e24cc481655748ef3619b8c9b6819537))

# [1.12.0](https://github.com/freegroup/CncCraft/compare/v1.11.0...v1.12.0) (2026-11-17)


### Features

* show sister app previews in start page and docs ([30131d9](https://github.com/freegroup/CncCraft/commit/30131d9644e947260bd80de63b5e673a8785dc9a))

# [1.11.0](https://github.com/freegroup/CncCraft/compare/v1.10.0...v1.11.0) (2026-11-17)


### Features

* promote sister apps PatternMaster and HoruCNC on the start screen ([1e60204](https://github.com/freegroup/CncCraft/commit/1e60204e27c3042be3dc02984fc60ed54ce091b8))

# [1.10.0](https://github.com/freegroup/CncCraft/compare/v1.9.1...v1.10.0) (2026-11-16)


### Features

* add spiral pocket clearing and refactor strategies into sub-module ([534bbec](https://github.com/freegroup/CncCraft/commit/534bbecc2958079b08ee445b646438b77cb21f7d))

## [1.9.1](https://github.com/freegroup/CncCraft/compare/v1.9.0...v1.9.1) (2026-11-15)


### Bug Fixes

* Code-Änderungen ohne feat:/fix: automatisch als Patch freigegeben ([5bfafaa](https://github.com/freegroup/CncCraft/commit/5bfafaabccf6f88712892c34a930851102dc8194))

# [1.9.0](https://github.com/freegroup/CncCraft/compare/v1.8.0...v1.9.0) (2026-11-15)


### Features

* a close button on every dialog, and "Apply" instead of "Calculate" ([e53ea6a](https://github.com/freegroup/CncCraft/commit/e53ea6ab5c589737f2c8127274c0b1879de174fe))

# [1.8.0](https://github.com/freegroup/CncCraft/compare/v1.7.0...v1.8.0) (2026-11-15)


### Features

* ramp into the material, number tools per job, give all dialogs one look ([b749774](https://github.com/freegroup/CncCraft/commit/b749774fcaab02ab6b27c02efef87bc784cbb69b))

# [1.7.0](https://github.com/freegroup/CncCraft/compare/v1.6.0...v1.7.0) (2026-11-15)


### Features

* export the drawing as DXF or SVG ([5833950](https://github.com/freegroup/CncCraft/commit/583395021c150227244f1aa4fdd359b54b83a815))
* new app icon and logo ([01e289b](https://github.com/freegroup/CncCraft/commit/01e289b6d971dec5465eaa3baa6770d4ca950dbf))

# [1.6.0](https://github.com/freegroup/CncCraft/compare/v1.5.0...v1.6.0) (2026-11-14)


### Features

* add a spline tool and show the real cutter in the 3D simulation ([a4fcf28](https://github.com/freegroup/CncCraft/commit/a4fcf28eb59f834f7328f2c6dea589fbe0616a46))

# [1.5.0](https://github.com/freegroup/CncCraft/compare/v1.4.0...v1.5.0) (2026-11-14)


### Bug Fixes

* take the thumbnail of a saved project before closing or opening something else ([93dcb20](https://github.com/freegroup/CncCraft/commit/93dcb20c2a9e4ea14cdcc2dc6c5a440f6360ebb7))


### Features

* run the simulation in real time ([dd501bc](https://github.com/freegroup/CncCraft/commit/dd501bc3e7d980e18708f4045755d5acc13d42fb))

# [1.4.0](https://github.com/freegroup/CncCraft/compare/v1.3.0...v1.4.0) (2026-11-14)


### Features

* simulate, preview and export side by side in the toolpath panel ([aee51cf](https://github.com/freegroup/CncCraft/commit/aee51cfb0d2d82af66a87b3678c1b433b8117b04))

# [1.3.0](https://github.com/freegroup/CncCraft/compare/v1.2.0...v1.3.0) (2026-11-14)


### Bug Fixes

* draw the unsaved-changes dot and the edit pencil instead of using glyphs ([c385bde](https://github.com/freegroup/CncCraft/commit/c385bdee69dce2d0c6514fdfd9d05bea021dde8b))


### Features

* describe the job in a header at the top of every G-code file ([b943dc9](https://github.com/freegroup/CncCraft/commit/b943dc9af55d5f318d94476b60bdb817487bc361))
* drag dimension lines to move them ([16c494d](https://github.com/freegroup/CncCraft/commit/16c494de9be1ffb160e54e1408f359091e6e331a))
* export window asks for the toolpaths only when it makes a difference ([d0f3353](https://github.com/freegroup/CncCraft/commit/d0f3353995b7101a4e03d611653b07abf2db3049))
* give every dialog the same button row ([d1b7739](https://github.com/freegroup/CncCraft/commit/d1b7739f53c6484f5d1afb14bddab1c14fea364c))
* one export window for the toolpaths ([2def6a2](https://github.com/freegroup/CncCraft/commit/2def6a28fc0b4600388ce3cfa2fc423b30cfb15b))
* show the version and the GitHub link in the About window ([830b37d](https://github.com/freegroup/CncCraft/commit/830b37d950e3fc622fa4793ca2d508e2a89e3793))

# [1.2.0](https://github.com/freegroup/CncCraft/compare/v1.1.0...v1.2.0) (2026-11-13)


### Features

* DXF-Dateien importieren und Formen gruppieren ([1d16ea0](https://github.com/freegroup/CncCraft/commit/1d16ea0c26f1caccfe4a9d09434a018f00e4672e))
* G-Code-Fahrt in der 3D-Ansicht und eigene Transformer für G-Code ([f983720](https://github.com/freegroup/CncCraft/commit/f9837203fb9e3db766c2fcb00cb5f7658c1d2d8f))
* Oberfläche auf Deutsch und Englisch, Beenden mit Rückfrage unter macOS, dezentere Constraints ([2839578](https://github.com/freegroup/CncCraft/commit/2839578ba6f90ffcb51ff965faf70367078427f4))
* Übersetzungs-Grundlage mit rust-i18n und englischen Texten ([3024283](https://github.com/freegroup/CncCraft/commit/30242833b4f5ab3eaf77a208c679af6b1239f720))
* Werkzeuge bearbeiten, neu anlegen und dauerhaft speichern ([01a91f3](https://github.com/freegroup/CncCraft/commit/01a91f3ab4e7113c572a3fc18c6a72251016650b))
* Werkzeugpfade-Liste zeigt die Wege der gewählten Form, Einstellungen bleiben erhalten ([d647ab9](https://github.com/freegroup/CncCraft/commit/d647ab99428d2dccc011bb1751c2cc6aa707db92))

# [1.1.0](https://github.com/freegroup/CncCraft/compare/v1.0.0...v1.1.0) (2026-11-13)


### Features

* konfigurierbare Postprozessoren, Ausgabe aller Werkzeugwege, zuletzt verwendete Dateien, verbesserte 3D-Vorschau ([a6afb01](https://github.com/freegroup/CncCraft/commit/a6afb013315df5d1a5e844fc32454befdad025c9))

# 1.0.0 (2026-11-12)


### Features

* test build ([6090186](https://github.com/freegroup/CncCraft/commit/6090186d0d3adbe5996ff17ad264bdd4274c6428))

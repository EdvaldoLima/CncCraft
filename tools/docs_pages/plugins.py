"""Kategorie „Plugins“ – Formen aus JavaScript: Konzept, Befehle, Galerie und Playground.

GALLERY ordnet die Plugins aus crates/cnc-plugins/gallery den Themen zu und gibt ihnen ihren
englischen Titel und Text; der deutsche kommt aus dem Plugin selbst (name, help).
"""

C = "plugins"

# Themen der Galerie, in dieser Reihenfolge.
GALLERY_CATEGORIES = [
    {"id": "grundlagen", "title": "Grundlagen", "title_en": "Basics"},
    {"id": "muster", "title": "Muster", "title_en": "Patterns"},
    {"id": "mechanik", "title": "Mechanik", "title_en": "Mechanics"},
    {"id": "motor", "title": "Motor Mount", "title_en": "Motor Mount"},
    {"id": "aluprofil", "title": "Aluprofil", "title_en": "Aluminium extrusion"},
    {"id": "elektronik", "title": "Elektronik", "title_en": "Electronics"},
    {"id": "kisten", "title": "Kisten", "title_en": "Boxes"},
    # what lies in crates/cnc-plugins/gallery/ without an entry below lands here by itself
    {"id": "weitere", "title": "Weitere", "title_en": "More"},
]

# (Datei ohne .js, Thema, englischer Titel, englischer Text). Eine Datei in gallery/ ohne Eintrag
# hier kommt trotzdem in die Galerie: unter „Weitere“, mit Name und Hilfe aus der Datei (auch englisch).
GALLERY = [
    ("rechteck", "grundlagen", "Rectangle", "A rectangle, with round corners if you like."),
    ("ring", "grundlagen", "Ring", "A disc with a hole in the middle."),
    ("lochreihe", "grundlagen", "Row of holes", "Holes in a row, evenly spaced."),
    ("lochraster", "grundlagen", "Grid of holes", "A grid of holes, columns by rows."),
    ("lochkreis", "grundlagen", "Bolt circle", "Holes on a circle, for a flange for example."),
    ("vieleck", "grundlagen", "Regular polygon", "A regular polygon with any number of corners."),
    ("stern", "grundlagen", "Star", "A star with any number of tips and any depth."),
    ("spirale", "grundlagen", "Spiral", "An Archimedean spiral as an open line, to engrave."),
    ("welle", "grundlagen", "Wave", "A sine wave as an open line, for a decorative edge for example."),
    ("herz", "grundlagen", "Heart", "A heart made of Bezier curves."),
    ("schild", "grundlagen", "Sign", "A plate with round or chamfered corners and screw holes."),
    ("waben", "muster", "Honeycomb", "Hexagonal holes in a honeycomb, for a vent for example."),
    ("waben_flaeche", "muster", "Honeycomb area", "An area full of honeycomb cells with a set web; the cells are cut off at the border."),
    ("lueftungsgitter", "muster", "Vent", "Parallel slots with round ends in a plate with round corners."),
    ("dieter_dots", "muster", "Dieter Dots", "Holes in rings around a middle hole, all equally far apart, like the Braun speakers by Dieter Rams. Give the outer diameter and the hole size; rings and spacing are worked out."),
    ("dieter_strip", "muster", "Dieter Strip", "Horizontal slots in a circle, split down the middle, like the Braun speakers by Dieter Rams. Give the outer diameter and the least slot width; rows, slot width and lengths are worked out to the proportions of the original."),
    ("dieter_spiral", "muster", "Dieter Spiral", "Holes along a spiral, small inside and growing outwards, in the style of Dieter Rams. Give outer and inner diameter and the big and small hole."),
    ("boom", "muster", "Boom", "Holes in rings with a six-fold symmetry, big inside and smaller towards the edge; the outer ring lies exactly on the diameter."),
    ("donut", "muster", "Donut", "A ring of holes on a grid, like a halftone picture: big in the middle of the ring, smaller towards its inner and outer edge."),
    ("morse", "muster", "Morse", "Slanted rows of slots in a circle, broken at random like Morse code. The seed picks the pattern, the angle the slant."),
    ("calculus", "muster", "Calculus", "A rectangular field of columns of horizontal slots, every web equally wide."),
    ("claudia", "muster", "Claudia", "A fixed motif of dots, slanted slots and an X, scaled as a whole so the X grows with it."),
    ("dense", "muster", "Dense", "A square of diagonal bars growing from thin at the top right to thick at the bottom left."),
    ("bone", "muster", "Bone", "Bones of two round ends and a slim waist, lying and standing in turns so they hook into each other."),
    ("windrad", "muster", "Pinwheel", "Pluses of five round holes, each with four slots turning around it like a pinwheel, like a perforated sheet."),
    ("rosette", "muster", "Rose", "A rose curve with any number of petals, to engrave."),
    ("schneeflocke", "muster", "Snowflake", "The Koch snowflake: every step makes the edge finer."),
    ("zahnrad", "mechanik", "Spur gear (involute)", "A spur gear with involute teeth, a bore and a keyway."),
    ("gear", "mechanik", "Gear", "A gear with straight teeth and a bore."),
    ("sechskant", "mechanik", "Hexagon (across flats)", "A hexagon by its width across flats, e.g. to hold a nut (M3 5.5 · M4 7 · M5 8 · M6 10 · M8 13 · M10 17 · M12 19 mm), with a bolt hole if you like."),
    ("zahnstange", "mechanik", "Gear rack", "A rack that meshes with an involute gear of the same module."),
    ("ziffernblatt", "mechanik", "Clock face", "A clock face with hour and minute marks and a hole for the movement."),
    ("nema14", "motor", "NEMA 14", "Screw holes and the opening for the centring collar of a NEMA 14 stepper motor, only the openings, with clearance and, if you like, as slots to tension a belt."),
    ("nema17", "motor", "NEMA 17", "Screw holes and the opening for the centring collar of a NEMA 17 stepper motor, only the openings, with clearance and, if you like, as slots to tension a belt."),
    ("nema23", "motor", "NEMA 23", "Screw holes and the opening for the centring collar of a NEMA 23 stepper motor, only the openings, with clearance and, if you like, as slots to tension a belt."),
    ("nema24", "motor", "NEMA 24", "Screw holes and the opening for the centring collar of a NEMA 24 stepper motor, only the openings, with clearance and, if you like, as slots to tension a belt."),
    ("nema34", "motor", "NEMA 34", "Screw holes and the opening for the centring collar of a NEMA 34 stepper motor, only the openings, with clearance and, if you like, as slots to tension a belt."),
    ("stirnplatte", "aluprofil", "End plate", "A plate for the end of a 20-series aluminium extrusion (2020, 2040, 4040 …): M5 holes on the 20 mm grid of the core bores."),
    ("raspberry_pi", "elektronik", "Raspberry Pi", "The mounting holes of a Raspberry Pi, with its outline and a base plate if you like."),
    ("arduino", "elektronik", "Arduino", "The mounting holes of an Arduino UNO or Mega 2560, with outline and base plate."),
    ("kiste", "kisten", "Box", "A box of butt-jointed boards, laid out flat to cut."),
    ("fingerkiste", "kisten", "Box with finger joints", "A box with finger joints on every edge, laid out flat to cut."),
]

# Der Kasten „Ein Plugin von der KI schreiben lassen“: der Ablauf, der Knopf, der agent.md kopiert,
# und die Adresse der Datei (agent-page.js macht den Knopf lebendig).
AGENT_URL = "https://freegroup.github.io/CncCraft/assets/plugins/agent.md"
AGENT_BOX = f"""<section class="agent-kasten">
<h2>Ein Plugin von der KI schreiben lassen</h2>
<p>Ein KI-Assistent wie Claude oder ChatGPT schreibt Ihnen ein Plugin nach Ihrer Beschreibung.
<strong>agent.md</strong> gibt ihm alles, was er dafür braucht: das Format, alle Befehle, die Regeln,
worauf er achten muss, und geprüfte Beispiele.</p>
<ol>
<li>agent.md in die Zwischenablage kopieren.</li>
<li>In den Chat des Assistenten einfügen und beschreiben, was das Plugin zeichnen soll – zum Beispiel:
„Eine runde Kabeldurchführung, 60 mm, mit drei Schraublöchern.“</li>
<li>Den Code im [[plugin-playground|Playground]] ausprobieren, oder gleich in CncCraft im Plugin-Fenster
unter „Neues Plugin“ einfügen und speichern.</li>
<li>Meldet das Plugin einen Fehler, die Meldung mit der Zeile an den Assistenten zurückgeben.</li>
</ol>
<p class="agent-knoepfe"><button type="button" class="knopf primaer" data-agent-md>agent.md kopieren</button>
<a class="knopf" href="ASSETS/plugins/agent.md">agent.md ansehen</a>
<span class="agent-status" aria-live="polite"></span></p>
<p class="agent-adresse">Kann der Assistent selbst Webseiten lesen, genügt die Adresse: <code>{AGENT_URL}</code></p>
</section>
<script src="ASSETS/plugins/agent.js"></script><script src="ASSETS/plugins/agent-page.js"></script>"""
AGENT_BOX_EN = f"""<section class="agent-kasten">
<h2>Let an AI write a plugin</h2>
<p>An AI assistant such as Claude or ChatGPT writes a plugin for you from your description.
<strong>agent.md</strong> gives it everything it needs: the format, every command, the rules, what to
watch out for, and tested examples.</p>
<ol>
<li>Copy agent.md to the clipboard.</li>
<li>Paste it into the assistant's chat and describe what the plugin should draw – for example:
“A round cable grommet, 60 mm, with three screw holes.”</li>
<li>Try the code in the [[plugin-playground|playground]], or paste it straight into CncCraft's plugin
window under “New plugin” and save it.</li>
<li>If the plugin reports a mistake, give the message with its line back to the assistant.</li>
</ol>
<p class="agent-knoepfe"><button type="button" class="knopf primaer" data-agent-md>Copy agent.md</button>
<a class="knopf" href="ASSETS/plugins/agent.md">View agent.md</a>
<span class="agent-status" aria-live="polite"></span></p>
<p class="agent-adresse">If the assistant can read web pages itself, the address is enough: <code>{AGENT_URL}</code></p>
</section>
<script src="ASSETS/plugins/agent.js"></script><script src="ASSETS/plugins/agent-page.js"></script>"""

# Wo die Skripte und das Stylesheet liegen; build_docs.py ersetzt ASSETS/ durch den relativen Pfad.
STYLE = '<link rel="stylesheet" href="ASSETS/plugins/plugins.css">'
SCRIPTS = ('<script src="ASSETS/plugins/prelude.js"></script>'
           '<script src="ASSETS/plugins/gallery.js"></script>'
           '<script src="ASSETS/plugins/runtime.js"></script>')

EXAMPLE = """<pre><code>// Everything in mm; y goes up; [0, 0] is where the shape is placed.
export default {
  name: "Platte",
  help: "Eine Platte mit einem Loch.",

  params: {
    width: { label: "Breite", type: "length", default: 80, min: 1 },
    hole:  { label: "Loch-Ø", type: "length", default: 10, min: 1 },
  },

  draw({ width, hole }, cad) {
    cad.polygon("plate", [[-width / 2, -20], [width / 2, -20], [width / 2, 20], [-width / 2, 20]]);
    cad.circle("hole", 0, 0, hole / 2);
  },
};</code></pre>"""

PAGES = [
    {
        "slug": "plugins", "cat": C, "title": "Plugins: Formen aus JavaScript",
        "title_en": "Plugins: shapes from JavaScript", "neu": True,
        "lead": "Ein Plugin ist eine kleine JavaScript-Datei, die aus ein paar Werten eine Form zeichnet – ein Zahnrad, eine Kiste, ein Lochbild. Sie erscheint als Werkzeug in der Palette, ihre Werte stehen unter „Eigenschaften“.",
        "lead_en": "A plugin is a small JavaScript file that draws a shape from a few values – a gear, a box, a hole pattern. It shows up as a tool in the palette, its values sit under “Properties”.",
        "body": f"""
<h2>Die Idee</h2>
<p>Manche Formen beschreibt man besser mit ein paar Zahlen als mit der Maus: ein Zahnrad mit 24
Zähnen und Modul 2, eine Kiste 120 × 80 × 60 mm, die Befestigungslöcher eines Raspberry Pi. Ein
Plugin rechnet so eine Form aus. Ändern Sie einen Wert, zeichnet es die Form sofort neu.</p>
<ul>
<li>Ein Plugin <strong>zeichnet nur</strong>: offene Linien und geschlossene Umrisse, mit harten oder
runden Ecken. Werkzeugwege legen Sie wie bei jeder anderen Form selbst an.</li>
<li>Jeder Umriss hat einen <strong>Namen</strong> („hole 1“, „plate“ …). Einzelne Umrisse lassen sich
anklicken und für sich fräsen – auch dann noch, wenn sich die Werte ändern.</li>
<li>Gleiche Werte geben immer die gleiche Form: Ein Plugin kennt keine Uhrzeit, keine Dateien und kein
Netz, und <code>Math.random</code> beginnt immer gleich.</li>
</ul>
<h2>Ein Plugin einsetzen</h2>
<p>Die Plugins stehen ganz unten in der Werkzeugpalette, unter einer Linie mit der Überschrift
„Plugins“. Wählen Sie eines und klicken Sie in die Zeichnung: Dort liegt dann sein Nullpunkt. Unter
<em>Eigenschaften</em> stehen seine Felder.</p>
<ul>
<li><strong>Zahlenfelder nehmen auch Formeln</strong> und Variablen, etwa <code>platte_d</code> für die
Plattendicke oder <code>breite / 2</code>. Das Plugin bekommt immer nur die ausgerechnete Zahl; ändert
sich die Variable, zeichnet es neu.</li>
<li>Verschieben, Drehen und Spiegeln gehen wie bei jeder Form. Die <strong>Größe</strong> ändern Sie über
die Felder, nicht mit den Anfassern.</li>
<li><strong>Vom Plugin lösen</strong> macht aus der Form gewöhnliche Vektoren, die Sie danach frei
bearbeiten – das Plugin zeichnet sie dann nicht mehr.</li>
</ul>
<h2>Plugins schreiben und ändern</h2>
<p><em>Hilfe ▸ Plugins…</em> (oder <strong>Plugin bearbeiten</strong> unter „Eigenschaften“) öffnet das
Plugin-Fenster: links die Liste aller Plugins, rechts der Code mit Farben, Vorschlägen beim Tippen und
Fehlermeldungen samt Zeile, daneben eine Vorschau mit den Feldern. <strong>Speichern</strong> übernimmt
die Änderung, und jede Form dieses Plugins in der Zeichnung wird neu gezeichnet.</p>
<p>Jedes Plugin ist eine Datei im Ordner <code>plugins</code> der App; der Pfad steht unten im
Plugin-Fenster. Eine Datei, die Sie dort ablegen – etwa aus der [[plugin-galerie|Galerie]] –, ist sofort da.</p>
<h2>So sieht ein Plugin aus</h2>
{EXAMPLE}
<p>Alle Befehle und Feldtypen stehen unter [[plugin-befehle]]. Zum Ausprobieren ohne Installation gibt es
den [[plugin-playground|Playground]] im Browser, mit vielen Beispielen in der [[plugin-galerie|Galerie]].</p>
""",
        "body_en": f"""
<h2>The idea</h2>
<p>Some shapes are better described with a few numbers than with the mouse: a gear with 24 teeth and
module 2, a box of 120 × 80 × 60 mm, the mounting holes of a Raspberry Pi. A plugin works such a shape
out. Change a value and it draws the shape again at once.</p>
<ul>
<li>A plugin <strong>only draws</strong>: open lines and closed outlines, with sharp or round corners.
You make the toolpaths yourself, as for any other shape.</li>
<li>Every outline has a <strong>name</strong> (“hole 1”, “plate” …). Single outlines can be clicked and
milled on their own – even after the values change.</li>
<li>The same values always give the same shape: a plugin knows no clock, no files and no network, and
<code>Math.random</code> always starts the same way.</li>
</ul>
<h2>Using a plugin</h2>
<p>The plugins sit at the very bottom of the tool palette, under a line headed “Plugins”. Pick one and
click into the drawing: that is where its zero point goes. Its fields are under <em>Properties</em>.</p>
<ul>
<li><strong>Number fields take formulas too</strong> and variables, such as <code>platte_d</code> for the
board's thickness or <code>breite / 2</code>. The plugin only ever gets the number worked out; when the
variable changes, it draws again.</li>
<li>Moving, turning and mirroring work as for any shape. You change its <strong>size</strong> with the
fields, not with the handles.</li>
<li><strong>Free from plugin</strong> turns the shape into ordinary vectors you can then edit freely –
the plugin no longer draws them.</li>
</ul>
<h2>Writing and changing plugins</h2>
<p><em>Help ▸ Plugins…</em> (or <strong>Edit plugin</strong> under “Properties”) opens the plugin window:
the list of all plugins on the left, the code with colours, suggestions while typing and error messages
with their line on the right, next to a preview with the fields. <strong>Save</strong> takes the change,
and every shape of that plugin in the drawing is drawn again.</p>
<p>Every plugin is a file in the app's <code>plugins</code> folder; its path is shown at the bottom of
the plugin window. A file you put there – from the [[plugin-galerie|gallery]], say – is there at once.</p>
<h2>What a plugin looks like</h2>
{EXAMPLE}
<p>All commands and field types are listed under [[plugin-befehle]]. To try things without installing
anything, there is the [[plugin-playground|playground]] in the browser, with many examples in the
[[plugin-galerie|gallery]].</p>
""",
    },
    {
        "slug": "plugin-befehle", "cat": C, "title": "Plugin-Befehle",
        "title_en": "Plugin commands", "neu": True,
        "lead": "Alles, was ein Plugin kennt: der Aufbau der Datei, die Feldtypen, die Zeichenbefehle und der Stift für das Icon.",
        "lead_en": "Everything a plugin knows: how the file is built, the field types, the drawing commands and the pen for the icon.",
        "body": """
<h2>Aufbau</h2>
<p>Ein Plugin ist eine JavaScript-Datei mit <code>export default {&nbsp;…&nbsp;}</code>. Alle Maße sind in
Millimetern, y zeigt nach oben, und <code>[0, 0]</code> ist der Punkt, an dem die Form eingefügt wird.</p>
<table>
<tr><th>Eintrag</th><th>Bedeutung</th></tr>
<tr><td><code>name</code></td><td>Der Name in der Palette (Pflicht).</td></tr>
<tr><td><code>help</code></td><td>Ein Satz für den Tooltip.</td></tr>
<tr><td><code>params</code></td><td>Die Felder unter „Eigenschaften“, siehe unten.</td></tr>
<tr><td><code>draw(values, cad)</code></td><td>Zeichnet die Form (Pflicht). <code>values</code> hält die Werte der Felder.</td></tr>
<tr><td><code>icon(pen)</code></td><td>Zeichnet das Icon der Palette (sonst ein Puzzleteil).</td></tr>
</table>
<h2>Felder</h2>
<p>Jedes Feld hat ein <code>label</code>, einen <code>type</code> und einen <code>default</code>; dazu
wahlweise <code>min</code>, <code>max</code> und einen <code>help</code>-Text.</p>
<table>
<tr><th>type</th><th>Wert im Code</th></tr>
<tr><td><code>length</code></td><td>eine Länge in mm</td></tr>
<tr><td><code>angle</code></td><td>ein Winkel in Grad</td></tr>
<tr><td><code>number</code></td><td>eine Zahl</td></tr>
<tr><td><code>int</code></td><td>eine ganze Zahl</td></tr>
<tr><td><code>bool</code></td><td><code>true</code> oder <code>false</code> (ein Häkchen)</td></tr>
<tr><td><code>text</code></td><td>ein Text</td></tr>
<tr><td><code>choice</code></td><td>einer der Schlüssel aus <code>options</code>, z. B. <code>options: {&nbsp;round: "rund", sharp: "eckig"&nbsp;}</code></td></tr>
</table>
<p>Der <code>default</code> eines Zahlenfelds darf eine Formel sein, etwa <code>default: "platte_d"</code>:
Die Materialstärke folgt dann der Platte. Im Code kommt immer die ausgerechnete Zahl an.</p>
<h2>Zeichnen</h2>
<table>
<tr><th>Befehl</th><th>Zeichnet</th></tr>
<tr><td><code>cad.polygon(name, points)</code></td><td>einen geschlossenen Umriss</td></tr>
<tr><td><code>cad.polyline(name, points)</code></td><td>eine offene Linie</td></tr>
<tr><td><code>cad.circle(name, x, y, r)</code></td><td>einen Kreis</td></tr>
</table>
<p>Jeder Name darf nur einmal vorkommen. Ein Punkt in <code>points</code> ist</p>
<ul>
<li><code>[x, y]</code> – eine harte Ecke,</li>
<li><code>{&nbsp;x, y, tension: 0.3&nbsp;}</code> – eine runde Ecke (0 hart, 1 ganz rund),</li>
<li><code>{&nbsp;x, y, in: [dx, dy], out: [dx, dy]&nbsp;}</code> – ein Bezierpunkt: Die Griffe stehen vom Punkt aus
gemessen und sagen, woher die Kurve kommt und wohin sie geht.</li>
</ul>
<h2>Das Icon</h2>
<p><code>icon(pen)</code> zeichnet auf einem Raster von 24 Punkten um die Mitte (y nach unten):
<code>pen.solid(points)</code> gefüllt, <code>pen.hollow(points)</code> als Loch,
<code>pen.outline(points)</code>, <code>pen.line(points)</code> und <code>pen.dashed(points)</code> als Linie,
<code>pen.node(x, y)</code> und <code>pen.dot(x, y)</code> als Punkt. Helfer liefern fertige Punkte:
<code>pen.disc(x, y, r)</code>, <code>pen.ellipse(x, y, rx, ry)</code>, <code>pen.polygon(n, r, x, y)</code>
und <code>pen.rrect(x, y, w, h, r)</code>.</p>
<h2>Grenzen</h2>
<ul>
<li>Ein Plugin läuft höchstens zwei Sekunden und darf zusammen bis zu 100&nbsp;000 Punkte zeichnen.</li>
<li><code>Math</code>, <code>JSON</code>, <code>Array</code> &amp; Co. sind da, ohne Import. <code>Date</code>,
Dateien und das Netz gibt es nicht; <code>Math.random</code> beginnt bei jedem Lauf gleich.</li>
<li>Ein Fehler zeigt seine Zeile; die Form in der Zeichnung bleibt dann, wie sie war.</li>
</ul>
""",
        "body_en": """
<h2>How a plugin is built</h2>
<p>A plugin is a JavaScript file with <code>export default {&nbsp;…&nbsp;}</code>. All sizes are in
millimetres, y points up, and <code>[0, 0]</code> is the point where the shape is placed.</p>
<table>
<tr><th>Entry</th><th>Meaning</th></tr>
<tr><td><code>name</code></td><td>The name in the palette (required).</td></tr>
<tr><td><code>help</code></td><td>One sentence for the tooltip.</td></tr>
<tr><td><code>params</code></td><td>The fields under “Properties”, see below.</td></tr>
<tr><td><code>draw(values, cad)</code></td><td>Draws the shape (required). <code>values</code> holds the fields' values.</td></tr>
<tr><td><code>icon(pen)</code></td><td>Draws the icon in the palette (a puzzle piece otherwise).</td></tr>
</table>
<h2>Fields</h2>
<p>Every field has a <code>label</code>, a <code>type</code> and a <code>default</code>; optionally
<code>min</code>, <code>max</code> and a <code>help</code> text.</p>
<table>
<tr><th>type</th><th>Value in the code</th></tr>
<tr><td><code>length</code></td><td>a length in mm</td></tr>
<tr><td><code>angle</code></td><td>an angle in degrees</td></tr>
<tr><td><code>number</code></td><td>a number</td></tr>
<tr><td><code>int</code></td><td>a whole number</td></tr>
<tr><td><code>bool</code></td><td><code>true</code> or <code>false</code> (a tick box)</td></tr>
<tr><td><code>text</code></td><td>a text</td></tr>
<tr><td><code>choice</code></td><td>one of the keys of <code>options</code>, e.g. <code>options: {&nbsp;round: "rund", sharp: "eckig"&nbsp;}</code></td></tr>
</table>
<p>The <code>default</code> of a number field may be a formula, such as <code>default: "platte_d"</code>: the
material thickness then follows the board. The code always gets the number worked out.</p>
<h2>Drawing</h2>
<table>
<tr><th>Command</th><th>Draws</th></tr>
<tr><td><code>cad.polygon(name, points)</code></td><td>a closed outline</td></tr>
<tr><td><code>cad.polyline(name, points)</code></td><td>an open line</td></tr>
<tr><td><code>cad.circle(name, x, y, r)</code></td><td>a circle</td></tr>
</table>
<p>Every name may be used only once. A point in <code>points</code> is</p>
<ul>
<li><code>[x, y]</code> – a sharp corner,</li>
<li><code>{&nbsp;x, y, tension: 0.3&nbsp;}</code> – a round corner (0 sharp, 1 fully round),</li>
<li><code>{&nbsp;x, y, in: [dx, dy], out: [dx, dy]&nbsp;}</code> – a Bezier point: the handles are measured from
the point and say where the curve comes from and where it goes.</li>
</ul>
<h2>The icon</h2>
<p><code>icon(pen)</code> draws on a grid of 24 points around the middle (y down):
<code>pen.solid(points)</code> filled, <code>pen.hollow(points)</code> as a hole,
<code>pen.outline(points)</code>, <code>pen.line(points)</code> and <code>pen.dashed(points)</code> as lines,
<code>pen.node(x, y)</code> and <code>pen.dot(x, y)</code> as points. Helpers give ready-made points:
<code>pen.disc(x, y, r)</code>, <code>pen.ellipse(x, y, rx, ry)</code>, <code>pen.polygon(n, r, x, y)</code>
and <code>pen.rrect(x, y, w, h, r)</code>.</p>
<h2>Limits</h2>
<ul>
<li>A plugin runs for at most two seconds and may draw up to 100,000 points in all.</li>
<li><code>Math</code>, <code>JSON</code>, <code>Array</code> and the like are there, without an import.
There is no <code>Date</code>, no files and no network; <code>Math.random</code> starts the same on every run.</li>
<li>An error shows its line; the shape in the drawing then stays as it was.</li>
</ul>
""",
    },
    {
        "slug": "plugin-galerie", "cat": C, "title": "Plugin-Galerie",
        "title_en": "Plugin gallery", "neu": True,
        "lead": "Viele fertige Plugins zum Ansehen, Ausprobieren und Lernen – von der ersten Schleife bis zum Evolventen-Zahnrad. Ein Klick öffnet eines im Playground.",
        "lead_en": "Many ready-made plugins to look at, try and learn from – from the first loop to an involute gear. A click opens one in the playground.",
        "body": f"""{STYLE}
<p>Jede Karte zeigt, was das Plugin mit seinen Standardwerten zeichnet – live im Browser, mit derselben
Laufzeit wie CncCraft. Im [[plugin-playground|Playground]] ändern Sie die Werte und den Code und laden
das Plugin für den Plugin-Ordner herunter.</p>
{AGENT_BOX}
<div id="plugin-galerie" data-playground="ROOT/playground/index.html"></div>
{SCRIPTS}<script src="ASSETS/plugins/gallery-page.js"></script>
""",
        "body_en": f"""{STYLE}
<p>Every card shows what the plugin draws with its default values – live in the browser, with the same
runtime as CncCraft. In the [[plugin-playground|playground]] you change the values and the code, and
download the plugin for your plugin folder.</p>
{AGENT_BOX_EN}
<div id="plugin-galerie" data-playground="ROOT/playground/index.html"></div>
{SCRIPTS}<script src="ASSETS/plugins/gallery-page.js"></script>
""",
    },
    {
        "slug": "plugin-playground", "cat": C, "title": "Plugin-Playground",
        "title_en": "Plugin playground", "neu": True,
        "lead": "Plugins im Browser schreiben und ausprobieren, wie auf den bekannten Code-Spielwiesen: Code links, Vorschau rechts, Konsole unten. Jede Änderung wird sofort neu gezeichnet.",
        "lead_en": "Write and try plugins in the browser, like on the well-known code playgrounds: code on the left, preview on the right, console below. Every change is drawn again at once.",
        "body": """
<p><a class="knopf primaer" href="ROOT/playground/index.html">Playground öffnen</a></p>
<h2>Was er kann</h2>
<ul>
<li><strong>Der Editor</strong> ist der von Visual Studio Code: Farben, Klammern, Einrückung, rote Wellenlinien bei
Fehlern und Vorschläge nach <code>cad.</code> und <code>pen.</code>.</li>
<li><strong>Die Vorschau</strong> zeichnet bei jeder Änderung neu, mit dem Nullpunkt als rotem Kreuz, den Maßen und dem Icon
des Plugins. Die Namen der Umrisse erscheinen, wenn Sie mit der Maus darauf zeigen.</li>
<li><strong>Felder und Werkstück</strong> stehen unter der Vorschau. Zahlenfelder nehmen auch Formeln wie <code>platte_d</code>; mit welchen Maßen sie rechnen, stellen Sie unter „Werkstück“ ein (Breite, Länge, Dicke).</li>
<li><strong>Die Konsole</strong> unten zeigt Fehler und alles, was das Plugin mit <code>console.log</code> schreibt – jeweils
mit der Zeile; ein Klick springt dorthin. In CncCraft selbst schreibt <code>console.log</code> nichts und stört nicht.</li>
<li><strong>Link teilen</strong> legt einen Link mit dem ganzen Code in die Zwischenablage, <strong>Herunterladen</strong>
speichert das Plugin als Datei für den Plugin-Ordner von CncCraft ([[plugins]]). Ihre Änderungen bleiben in diesem
Browser gespeichert, bis Sie „Zurücksetzen“ wählen.</li>
</ul>
<p>Beispiele zum Ausprobieren finden Sie in der [[plugin-galerie|Galerie]], alle Befehle unter [[plugin-befehle]].</p>
""",
        "body_en": """
<p><a class="knopf primaer" href="ROOT/playground/index.html">Open the playground</a></p>
<h2>What it does</h2>
<ul>
<li><strong>The editor</strong> is the one of Visual Studio Code: colours, brackets, indenting, red squiggles at mistakes and
suggestions after <code>cad.</code> and <code>pen.</code>.</li>
<li><strong>The preview</strong> draws again at every change, with the zero point as a red cross, the sizes and the plugin's
icon. The names of the outlines show when you point at them.</li>
<li><strong>Fields and workpiece</strong> sit below the preview. Number fields take formulas such as <code>platte_d</code> too; the sizes they work with are set under “Workpiece” (width, length, thickness).</li>
<li><strong>The console</strong> at the bottom shows errors and everything the plugin writes with <code>console.log</code> –
each with its line; a click goes there. In CncCraft itself <code>console.log</code> writes nothing and does no harm.</li>
<li><strong>Share link</strong> copies a link with the whole code to the clipboard, <strong>Download</strong> saves the plugin
as a file for CncCraft's plugin folder ([[plugins]]). Your changes are kept in this browser until you choose “Reset”.</li>
</ul>
<p>Examples to try are in the [[plugin-galerie|gallery]], all commands under [[plugin-befehle]].</p>
""",
    },
]

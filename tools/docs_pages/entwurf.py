"""Kategorie „Entwurfswerkzeuge“."""

C = "entwurf"

PAGES = [
    {
        "slug": "auswahlwerkzeug", "cat": C, "title": "Auswählen und verschieben",
        "title_en": "Select and move",
        "lead": "Mit dem Auswahlwerkzeug klicken Sie Formen an, verschieben sie und ändern ihre Größe.",
        "lead_en": "With the select tool you click shapes, move them and change their size.",
        "body_en": """
<p>The select tool (arrow, key <kbd>S</kbd>) is CncCraft's normal mode.</p>
<h2>Selecting</h2>
<ul>
<li><strong>Click</strong> a shape to select it. A click on empty space clears the selection.</li>
<li><strong>Drag a box</strong> to select all shapes inside it.</li>
<li><kbd>⇧</kbd> + click adds shapes to the selection or takes them out again. <kbd>⌘A</kbd> selects everything.</li>
</ul>
<p>The selection appears with a box, handles at the corners and a centre mark. The status line at the bottom shows the width and height of the selection.</p>
<h2>Moving and scaling</h2>
<ul>
<li><strong>Move:</strong> drag the shape – or the centre mark. With <kbd>⌥</kbd> or <kbd>⌃</kbd> while dragging a copy is made; with <kbd>⇧</kbd> nothing snaps.</li>
<li><strong>Arrow keys</strong> move the selection in small steps, with <kbd>⇧</kbd> ten times.</li>
<li><strong>Resize:</strong> drag a handle. <kbd>⇧</kbd> keeps the aspect ratio.</li>
</ul>
<h2>Typing dimensions</h2>
<p><kbd>Enter</kbd> with exactly one shape selected opens the dimension fields right at the shape (<em>Edit ▸ Edit dimensions</em>). With <kbd>↑</kbd> <kbd>↓</kbd> or <kbd>Tab</kbd> you switch fields. See [[eigenschaften-masse]].</p>
<h2>Help while moving</h2>
<p>While dragging, the selection snaps to nodes, centres, midpoints, job corners and the grid – more under [[einrasten]].</p>
""",
        "body": """
<p>Das Auswahlwerkzeug (Pfeil, Taste <kbd>S</kbd>) ist der Normalmodus von CncCraft.</p>
<h2>Auswählen</h2>
<ul>
<li><strong>Klick</strong> auf eine Form wählt sie. Ein Klick ins Leere hebt die Auswahl auf.</li>
<li><strong>Rahmen ziehen</strong> wählt alle Formen, die im Rahmen liegen.</li>
<li><kbd>⇧</kbd> + Klick fügt Formen der Auswahl hinzu oder nimmt sie wieder heraus. <kbd>⌘A</kbd> wählt alles.</li>
</ul>
<p>Die Auswahl erscheint mit einem Rahmen, Griffen an den Ecken und einer Mittenmarke. Unten in der Statuszeile stehen Breite und Höhe der Auswahl.</p>
<h2>Verschieben und skalieren</h2>
<ul>
<li><strong>Verschieben:</strong> die Form ziehen – oder die Mittenmarke. Mit <kbd>⌥</kbd> oder <kbd>⌃</kbd> beim Ziehen entsteht eine Kopie; mit <kbd>⇧</kbd> rastet nichts ein.</li>
<li><strong>Pfeiltasten</strong> verschieben die Auswahl in kleinen Schritten, mit <kbd>⇧</kbd> zehnfach.</li>
<li><strong>Größe ändern:</strong> an einem Griff ziehen. <kbd>⇧</kbd> hält das Seitenverhältnis.</li>
</ul>
<h2>Maße eintippen</h2>
<p><kbd>Enter</kbd> bei genau einer gewählten Form öffnet die Maßfelder direkt an der Form (<em>Bearbeiten ▸ Maße bearbeiten</em>). Mit <kbd>↑</kbd> <kbd>↓</kbd> oder <kbd>Tab</kbd> wechseln Sie die Felder. Siehe [[eigenschaften-masse]].</p>
<h2>Hilfen beim Verschieben</h2>
<p>Beim Ziehen rastet die Auswahl an Knoten, Mitten, Halbierungspunkten, Jobecken und Raster ein – mehr unter [[einrasten]].</p>
""",
    },
    {
        "slug": "transformieren", "cat": C, "title": "Objekte transformieren",
        "title_en": "Transform objects",
        "lead": "Das Formular „Objekte transformieren“ legt Lage und Größe einer Form durch Zahlen fest.",
        "lead_en": "The “Transform objects” form sets a shape's position and size by numbers.",
        "body_en": """
<p>The “Transform objects” button in the toolbar (<em>Mode</em> group) opens a form for the selected shape to the left of the drawing. It is the same block of fields as under [[eigenschaften-masse]]:</p>
<ul>
<li><strong>Centre X / Centre Y</strong> – where the shape's centre lies (from the job's origin).</li>
<li><strong>Width / Height</strong> for rectangle and ellipse, <strong>Radius</strong> for circle and polygon, <strong>Corners</strong> for the polygon, <strong>Corner radius</strong> for the rectangle.</li>
<li><strong>Text</strong> and <strong>Height</strong> for text.</li>
</ul>
<p>Every field takes numbers, formulas and variables ([[formeln-in-feldern]]). Change a value and the shape follows at once; a click on the cross closes the form.</p>
<p>If several shapes are selected, the form shows only their count – to move and scale them together use the [[auswahlwerkzeug|select tool]].</p>
""",
        "body": """
<p>Der Knopf „Objekte transformieren“ in der Werkzeugleiste (Gruppe <em>Modus</em>) öffnet links neben der Zeichnung ein Formular für die gewählte Form. Es ist dasselbe Feldblock wie unter [[eigenschaften-masse]]:</p>
<ul>
<li><strong>Mitte X / Mitte Y</strong> – wo der Mittelpunkt der Form liegt (vom Nullpunkt des Jobs aus).</li>
<li><strong>Breite / Höhe</strong> bei Rechteck und Ellipse, <strong>Radius</strong> bei Kreis und Polygon, <strong>Ecken</strong> beim Polygon, <strong>Eckradius</strong> beim Rechteck.</li>
<li><strong>Text</strong> und <strong>Höhe</strong> bei Text.</li>
</ul>
<p>Jedes Feld nimmt Zahlen, Formeln und Variablen an ([[formeln-in-feldern]]). Ändern Sie einen Wert, folgt die Form sofort; ein Klick auf das Kreuz schließt das Formular.</p>
<p>Sind mehrere Formen gewählt, zeigt das Formular nur deren Anzahl – zum gemeinsamen Verschieben und Skalieren benutzen Sie dann das [[auswahlwerkzeug]].</p>
""",
    },
    {
        "slug": "linie-polylinie", "cat": C, "title": "Linien und Polylinien zeichnen",
        "title_en": "Draw lines and polylines",
        "lead": "Mit dem Linienwerkzeug entstehen offene oder geschlossene Linienzüge aus Strecken.",
        "lead_en": "The line tool makes open or closed polylines from straight segments.",
        "body_en": """
<p>Choose the line tool (key <kbd>L</kbd>) and click the corner points into the drawing one after another. Between clicks a preview shows where the next segment leads. Snapping ([[einrasten]]) helps you hit points exactly.</p>
<table>
<tr><th>Key</th><th>Action</th></tr>
<tr><td><kbd>Enter</kbd> or double-click</td><td>finish the polyline (open)</td></tr>
<tr><td><kbd>Tab</kbd></td><td>close the polyline: the last point joins the first</td></tr>
<tr><td><kbd>Space</kbd></td><td>finish and start a new polyline at once</td></tr>
<tr><td><kbd>Esc</kbd></td><td>cancel</td></tr>
</table>
<p>Only closed polylines can be cut out or cleared. Open lines suit [[nut-werkzeugweg|slots]] and V-carving. A line with a width all round it is a [[langloch|slot]].</p>
<div class="tipp"><p>A single segment can later be set to a fixed length with <em>Distance</em> ([[abstand-bemassen]]) or made level or upright with <em>Level/upright</em> ([[waagrecht-senkrecht]]).</p></div>
""",
        "body": """
<p>Wählen Sie das Linienwerkzeug (Taste <kbd>L</kbd>) und klicken Sie nacheinander die Eckpunkte in die Zeichnung. Zwischen den Klicks zeigt eine Vorschau, wohin die nächste Strecke führt. Einrasthilfen ([[einrasten]]) helfen, Punkte genau zu treffen.</p>
<table>
<tr><th>Taste</th><th>Wirkung</th></tr>
<tr><td><kbd>Enter</kbd> oder Doppelklick</td><td>Linienzug beenden (offen)</td></tr>
<tr><td><kbd>Tab</kbd></td><td>Linienzug schließen: der letzte Punkt wird mit dem ersten verbunden</td></tr>
<tr><td><kbd>Leertaste</kbd></td><td>beenden und sofort einen neuen Linienzug beginnen</td></tr>
<tr><td><kbd>Esc</kbd></td><td>abbrechen</td></tr>
</table>
<p>Nur geschlossene Linienzüge lassen sich ausfräsen oder ausräumen. Offene Linien eignen sich für [[nut-werkzeugweg|Nuten]] und zum V-Carving. Eine Linie mit einer Breite ringsum ist ein [[langloch|Langloch]].</p>
<div class="tipp"><p>Eine einzelne Strecke lässt sich später mit <em>Abstand</em> auf eine feste Länge ([[abstand-bemassen]]) oder mit <em>Waagrecht/Senkrecht</em> ([[waagrecht-senkrecht]]) festlegen.</p></div>
""",
    },
    {
        "slug": "langloch", "cat": C, "title": "Langloch zeichnen",
        "title_en": "Drawing a slot",
        "lead": "Ein Langloch ist eine Mittellinie mit einem Radius ringsum – für Schlitze, Führungen und Langlöcher zum Verstellen.",
        "lead_en": "A slot is a centre line with a radius all round it – for slots, guides and adjustment holes.",
        "neu": True,
        "body_en": """
<p>The tool <strong>Slot</strong> sits in the line group of the tool column, next to <em>Line</em> and <em>Spline</em>.</p>
<h2>Drawing</h2>
<ul>
<li>Click the points of the centre line, as with a [[linie-polylinie|line]]. A straight slot needs two points; with more points the slot follows a bent centre line.</li>
<li>A double-click or <kbd>Enter</kbd> finishes it.</li>
</ul>
<p>The outline is the centre line with the radius all round it: round at both ends, the same width everywhere. A new slot has a radius of 5 mm, so it is 10 mm wide.</p>
<h2>Changing it</h2>
<ul>
<li>The <strong>radius</strong> is set under <em>Properties</em>. It takes [[formeln-in-feldern|formulas]] and [[variablen|variables]] like every size field.</li>
<li>The centre line is changed like a line: in [[knotenbearbeitung|node editing]] (<kbd>N</kbd>) you drag its points.</li>
<li>[[abstand-bemassen|Distances]] and the other constraints take the slot's points as they take a line's.</li>
</ul>
<div class="neu-box"><p>To mill a slot exactly as wide as the cutter, the [[nut-werkzeugweg|slot toolpath]] is often simpler: it runs along a line without drawing the outline. The slot shape is right when the slot is wider than the cutter or is to be cut out with a profile or a pocket.</p></div>
""",
        "body": """
<p>Das Werkzeug <strong>Langloch</strong> liegt in der Liniengruppe der Werkzeugleiste, neben <em>Linie</em> und <em>Spline</em>.</p>
<h2>Zeichnen</h2>
<ul>
<li>Klicken Sie die Punkte der Mittellinie, wie bei einer [[linie-polylinie|Linie]]. Ein gerades Langloch braucht zwei Punkte; mit mehr Punkten folgt es einer geknickten Mittellinie.</li>
<li>Doppelklick oder <kbd>Enter</kbd> beendet es.</li>
</ul>
<p>Der Umriss ist die Mittellinie mit dem Radius ringsum: an beiden Enden rund, überall gleich breit. Ein neues Langloch hat 5 mm Radius, ist also 10 mm breit.</p>
<h2>Ändern</h2>
<ul>
<li>Den <strong>Radius</strong> stellen Sie unter <em>Eigenschaften</em> ein. Er nimmt [[formeln-in-feldern|Formeln]] und [[variablen|Variablen]] wie jedes Maßfeld.</li>
<li>Die Mittellinie ändern Sie wie eine Linie: In der [[knotenbearbeitung|Knotenbearbeitung]] (<kbd>N</kbd>) ziehen Sie ihre Punkte.</li>
<li>[[abstand-bemassen|Abstände]] und die anderen Constraints nehmen die Punkte des Langlochs wie die einer Linie.</li>
</ul>
<div class="neu-box"><p>Soll ein Schlitz genau so breit werden wie der Fräser, ist der [[nut-werkzeugweg|Nut-Werkzeugweg]] oft einfacher: Er fährt eine Linie entlang, ohne dass ein Umriss gezeichnet wird. Das Langloch passt, wenn der Schlitz breiter als der Fräser ist oder mit Profil oder Tasche gefräst werden soll.</p></div>
""",
    },
    {
        "slug": "rechteck", "cat": C, "title": "Rechteck zeichnen",
        "title_en": "Draw a rectangle",
        "lead": "Rechtecke ziehen Sie von einer Ecke zur gegenüberliegenden auf; abgerundete Ecken sind ein Maßfeld.",
        "lead_en": "Draw rectangles from one corner to the opposite one; rounded corners are a dimension field.",
        "body_en": """
<p>Choose the rectangle (key <kbd>R</kbd>), press at a corner and drag to the opposite one. On release the rectangle is finished and selected.</p>
<p>Under [[eigenschaften-masse]] you set the centre, <strong>width</strong> and <strong>height</strong> exactly; the <strong>corner radius</strong> rounds the corners. The corner radius also affects the toolpaths.</p>
""",
        "body": """
<p>Wählen Sie das Rechteck (Taste <kbd>R</kbd>), drücken Sie an einer Ecke und ziehen Sie zur gegenüberliegenden. Beim Loslassen ist das Rechteck fertig und ausgewählt.</p>
<p>Unter [[eigenschaften-masse]] stellen Sie Mitte, <strong>Breite</strong> und <strong>Höhe</strong> genau ein; der <strong>Eckradius</strong> rundet die Ecken ab. Der Eckradius wirkt auch auf die Werkzeugwege.</p>
""",
    },
    {
        "slug": "kreis", "cat": C, "title": "Kreis zeichnen",
        "title_en": "Draw a circle",
        "lead": "Kreise zeichnen Sie vom Mittelpunkt aus; der Radius ist ein Maßfeld.",
        "lead_en": "Draw circles from the centre; the radius is a dimension field.",
        "body_en": """
<p>Choose the circle (key <kbd>C</kbd>), press on the centre and drag to the radius you want. The centre and radius can then be typed exactly under [[eigenschaften-masse]].</p>
<p>Circles are the basis for holes: the [[bohr-werkzeugweg|drilling toolpath]] drills in the centre of every selected circle.</p>
<p>Only a piece of a circle is drawn with the [[kreissegment|arc]].</p>
""",
        "body": """
<p>Wählen Sie den Kreis (Taste <kbd>C</kbd>), drücken Sie auf den Mittelpunkt und ziehen Sie bis zum gewünschten Radius. Mitte und Radius lassen sich danach unter [[eigenschaften-masse]] genau eintippen.</p>
<p>Kreise sind die Grundlage für Bohrungen: Der [[bohr-werkzeugweg|Bohr-Werkzeugweg]] bohrt in der Mitte jedes gewählten Kreises.</p>
<p>Nur ein Stück eines Kreises zeichnet das [[kreissegment|Kreissegment]].</p>
""",
    },
    {
        "slug": "kreissegment", "cat": C, "title": "Kreissegment zeichnen",
        "title_en": "Drawing an arc",
        "lead": "Ein Kreissegment ist ein Bogen, ein Stück eines Kreises zwischen zwei Winkeln.",
        "lead_en": "An arc is a piece of a circle between two angles.",
        "neu": True,
        "body_en": """
<p>The tool <strong>Arc</strong> sits next to <em>Circle</em> in the tool column.</p>
<h2>Drawing</h2>
<p>Drag from the centre outwards, as with a [[kreis|circle]]. A half arc appears; the distance you drag is its radius.</p>
<h2>Changing it</h2>
<p>Under <em>Properties</em> you set:</p>
<table>
<tr><th>Field</th><th>Meaning</th></tr>
<tr><td>Center X / Y</td><td>Where the centre of the circle lies.</td></tr>
<tr><td>Radius</td><td>The radius of the circle the arc belongs to.</td></tr>
<tr><td>Start angle, end angle</td><td>Where the arc begins and ends, in degrees; 0° points to the right, angles count anticlockwise.</td></tr>
</table>
<p>An arc is an open line: it can be part of a [[vektoren-trennen-verbinden|joined]] outline, take a [[tangente|tangent]] line, or be milled on its own with the [[nut-werkzeugweg|slot toolpath]].</p>
""",
        "body": """
<p>Das Werkzeug <strong>Kreissegment</strong> liegt neben <em>Kreis</em> in der Werkzeugleiste.</p>
<h2>Zeichnen</h2>
<p>Ziehen Sie vom Mittelpunkt aus nach außen, wie beim [[kreis|Kreis]]. Es entsteht ein halber Bogen; wie weit Sie ziehen, ist sein Radius.</p>
<h2>Ändern</h2>
<p>Unter <em>Eigenschaften</em> stellen Sie ein:</p>
<table>
<tr><th>Feld</th><th>Bedeutung</th></tr>
<tr><td>Mitte X / Y</td><td>Wo der Mittelpunkt des Kreises liegt.</td></tr>
<tr><td>Radius</td><td>Der Radius des Kreises, zu dem der Bogen gehört.</td></tr>
<tr><td>Startwinkel, Endwinkel</td><td>Wo der Bogen beginnt und endet, in Grad; 0° zeigt nach rechts, Winkel zählen gegen den Uhrzeigersinn.</td></tr>
</table>
<p>Ein Kreissegment ist eine offene Linie: Es kann Teil eines [[vektoren-trennen-verbinden|zusammengefügten]] Umrisses sein, eine [[tangente|Tangente]] bekommen oder allein mit dem [[nut-werkzeugweg|Nut-Werkzeugweg]] gefräst werden.</p>
""",
    },
    {
        "slug": "ellipse", "cat": C, "title": "Ellipse zeichnen",
        "title_en": "Draw an ellipse",
        "lead": "Eine Ellipse hat zwei Maße: Breite und Höhe.",
        "lead_en": "An ellipse has two dimensions: width and height.",
        "body_en": """
<p>Choose the ellipse and drag the bounding box it should fit into. Width and height can then be set more precisely under [[eigenschaften-masse]]. An ellipse with equal width and height is a circle.</p>
""",
        "body": """
<p>Wählen Sie die Ellipse und ziehen Sie den Begrenzungsrahmen auf, in den sie passen soll. Breite und Höhe stellen Sie danach unter [[eigenschaften-masse]] genauer ein. Eine Ellipse mit gleicher Breite und Höhe ist ein Kreis.</p>
""",
    },
    {
        "slug": "polygon", "cat": C, "title": "Polygon zeichnen",
        "title_en": "Draw a polygon",
        "lead": "Ein Polygon ist ein regelmäßiges Vieleck mit einstellbarer Eckenzahl.",
        "lead_en": "A polygon is a regular n-gon with an adjustable number of corners.",
        "body_en": """
<p>Choose the polygon, press on the centre and drag to the size you want. It has at least three corners; change the number of <strong>corners</strong> and the <strong>radius</strong> under [[eigenschaften-masse]]. The example contains a hexagon.</p>
""",
        "body": """
<p>Wählen Sie das Polygon, drücken Sie auf den Mittelpunkt und ziehen Sie bis zur gewünschten Größe. Es hat mindestens drei Ecken; die Zahl der <strong>Ecken</strong> und den <strong>Radius</strong> ändern Sie unter [[eigenschaften-masse]]. Das Beispiel enthält ein Sechseck.</p>
""",
    },
    {
        "slug": "text-erstellen", "cat": C, "title": "Text erstellen",
        "title_en": "Create text",
        "lead": "Text wird als Vektorform eingefügt und kann danach gefräst oder in Kurven umgewandelt werden.",
        "lead_en": "Text is inserted as a vector shape and can then be milled or converted to curves.",
        "body_en": """
<p>Choose the text tool and click in the drawing. A sample text is inserted; change its content in the <strong>Text</strong> field under [[eigenschaften-masse]], and the size with the <strong>Height</strong> field.</p>
<p>Below them you set how the letters stand: <strong>Letter spacing</strong> adds room between the letters in percent of the height (below 0 they come closer); the arrows ▲ ▼ beside the field, and ↑ ↓ while you type in it, change it by 1 %, with ⇧ by 10 %. The lines of a text of several lines stand centred under each other, as far apart as the font sets them. <strong>Kerning</strong> sets pairs like “AV” or “To” as close as the font says; it is on for new texts and off for texts from older files, so they keep the shape they were milled in. A tab stands for four blanks. A character the font has no letter for leaves a gap and shows as a warning in the document's problems.</p>
<p>Under <strong>Font</strong> the list begins with the fonts built into CncCraft: besides the one for outlines there are two single-line fonts for engraving, Relief SingleLine and Twin Sans, marked “single line, for engraving”. Their letters are open strokes drawn with smooth curves, not outlines: each stroke is one line for the cutter. They are cut along the line with the [[nut-werkzeugweg|slot toolpath]] – side <em>On the line</em>, cap <em>Outer</em>, so the cutter runs each stroke to its ends –, and a V-bit gives fine lines; a pocket or a profile cannot take them. They have umlauts and ß and one style each; Relief SingleLine also brings kerning.</p>
<p><strong>Stencil</strong> makes a stencil of the text: bridges hold the insides of letters such as O, A, B or 8 to the rest, so nothing falls out when the letters are cut out. Each bridge is an upright strip through the middle of an inside and on beyond the letter, as wide as <strong>Bridge width</strong> (3 mm to begin with, as wide as the usual cutter). A text in a single-line font has no insides and needs none.</p>
<p>Lettering suits [[vcarving-werkzeugweg|V-carving]] especially: the V-bit runs the letters at different depths by width. To edit the individual letter outlines, first convert the text [[in-kurven-umwandeln|to curves]].</p>
<p>A text can also fill a closed shape and follow it: see [[text-in-form]].</p>
""",
        "body": """
<p>Wählen Sie das Textwerkzeug und klicken Sie in die Zeichnung. Ein Beispieltext wird eingefügt; seinen Inhalt ändern Sie im Feld <strong>Text</strong> unter [[eigenschaften-masse]], die Größe mit dem Feld <strong>Höhe</strong>.</p>
<p>Darunter stellen Sie ein, wie die Buchstaben stehen: <strong>Zeichenabstand</strong> fügt Raum zwischen den Buchstaben hinzu, in Prozent der Höhe (unter 0 rücken sie zusammen); die Pfeile ▲ ▼ neben dem Feld und ↑ ↓ beim Tippen darin ändern ihn um 1 %, mit ⇧ um 10 %. Die Zeilen eines mehrzeiligen Textes stehen mittig untereinander, so weit auseinander, wie die Schrift es vorsieht. <strong>Kerning</strong> setzt Paare wie „AV“ oder „To“ so eng, wie die Schrift es vorsieht; es ist bei neuen Texten an und bei Texten aus älteren Dateien aus, damit sie die Form behalten, in der sie gefräst wurden. Ein Tabulator steht für vier Leerzeichen. Ein Zeichen, das die Schrift nicht kennt, lässt eine Lücke und erscheint als Warnung bei den Problemen des Dokuments.</p>
<p>Unter <strong>Schrift</strong> stehen in der Liste zuerst die Schriften, die CncCraft mitbringt: neben der für Umrisse zwei Einstrich-Schriften zum Gravieren, Relief SingleLine und Twin Sans, markiert mit „Einstrich, zum Gravieren“. Ihre Buchstaben sind offene Striche aus glatten Kurven, keine Umrisse: Jeder Strich ist eine Linie für den Fräser. Sie werden mit dem [[nut-werkzeugweg|Nut-Werkzeugweg]] entlang der Linie gefräst – Seite <em>Auf der Linie</em>, Kappe <em>Außen</em>, damit der Fräser jeden Strich bis an seine Enden fährt –, und ein V-Fräser gibt feine Linien; eine Tasche oder ein Profil nimmt sie nicht. Sie haben Umlaute und ß und je einen Schnitt; Relief SingleLine bringt auch Kerning mit.</p>
<p><strong>Schablone</strong> macht aus dem Text eine Schablone: Stege halten das Innere von Buchstaben wie O, A, B oder 8 mit dem Rest, damit beim Ausschneiden nichts herausfällt. Jeder Steg ist ein senkrechter Streifen durch die Mitte eines Inneren bis über den Buchstaben hinaus, so breit wie <strong>Breite der Stege</strong> (anfangs 3 mm, so breit wie der übliche Fräser). Ein Text in einer Einstrich-Schrift hat kein Inneres und braucht keine.</p>
<p>Schrift eignet sich besonders für das [[vcarving-werkzeugweg|V-Carving]]: Der V-Fräser fährt die Buchstaben je nach Breite unterschiedlich tief ab. Wollen Sie die einzelnen Buchstabenumrisse bearbeiten, wandeln Sie den Text zuerst [[in-kurven-umwandeln|in Kurven um]].</p>
<p>Ein Text kann auch eine geschlossene Form füllen und ihr folgen: siehe [[text-in-form]].</p>
""",
    },
    {
        "slug": "text-in-form", "cat": C, "title": "Text in eine Form gießen",
        "title_en": "Pouring text into a shape",
        "lead": "Ein Text kann eine geschlossene Form ausfüllen – einen Kreis, eine Ellipse, einen Linienzug – und folgt ihr, wenn sie sich ändert.",
        "lead_en": "A text can fill a closed shape – a circle, an ellipse, a polyline – and follows it when it changes.",
        "neu": True,
        "body_en": """
<p>Select a [[text-erstellen|text]]. Under <em>Properties</em> there is the section <strong>Envelope</strong>:</p>
<ol>
<li>Click <strong>Choose shape…</strong>.</li>
<li>Click the closed shape in the drawing the text is to fill: a polyline, spline, circle, ellipse, rectangle …</li>
</ol>
<p>The lettering is stretched to fill the shape: its left and right ends reach the outline's leftmost and rightmost points, and at every place across its bottom follows the outline's lower edge and its top the upper one. The section says which shape the text fills.</p>
<h2>What stays linked</h2>
<ul>
<li>Change the shape – move it, resize it, drag its nodes – and the text follows at once.</li>
<li>The text itself stays a text: change its words, font or height under <em>Properties</em> as before.</li>
<li>Toolpaths take the poured letters.</li>
<li><strong>Other shape…</strong> pours the text into another shape; <strong>Detach</strong> separates text and shape again, as if nothing had happened. Deleting one of the two releases it too.</li>
</ul>
<p>The link is kept like a constraint: it is undone with <kbd>⌘Z</kbd>, saved with the project and copied along with both shapes.</p>
""",
        "body": """
<p>Wählen Sie einen [[text-erstellen|Text]] aus. Unter <em>Eigenschaften</em> steht der Abschnitt <strong>Envelope</strong>:</p>
<ol>
<li>Klicken Sie auf <strong>Form wählen…</strong>.</li>
<li>Klicken Sie in der Zeichnung die geschlossene Form an, die der Text füllen soll: Linienzug, Spline, Kreis, Ellipse, Rechteck …</li>
</ol>
<p>Der Schriftzug wird so gestreckt, dass er die Form füllt: Sein linkes und rechtes Ende reichen bis an den linken und rechten Rand des Umrisses, und an jeder Stelle folgt seine Unterkante der unteren Kante des Umrisses, seine Oberkante der oberen. Der Abschnitt nennt, welche Form der Text füllt.</p>
<h2>Was verbunden bleibt</h2>
<ul>
<li>Ändern Sie die Form – verschieben, Größe ändern, Knoten ziehen –, folgt der Text sofort.</li>
<li>Der Text selbst bleibt ein Text: Wortlaut, Schrift und Höhe ändern Sie unter <em>Eigenschaften</em> wie bisher.</li>
<li>Werkzeugwege nehmen die gegossenen Buchstaben.</li>
<li><strong>Andere Form…</strong> gießt den Text in eine andere Form; <strong>Lösen</strong> trennt Text und Form wieder – als ob nie etwas gewesen wäre. Wird eine der beiden gelöscht, löst sich die Verbindung ebenfalls.</li>
</ul>
<p>Die Verbindung wird wie ein Constraint gehalten: <kbd>⌘Z</kbd> nimmt sie zurück, sie wird mit dem Projekt gespeichert und mit beiden Formen kopiert.</p>
""",
    },
    {
        "slug": "knotenbearbeitung", "cat": C, "title": "Knoten bearbeiten",
        "title_en": "Node editing",
        "lead": "Im Knotenmodus ziehen Sie die Eckpunkte einer Form einzeln, fügen welche ein oder löschen sie.",
        "lead_en": "In node mode you drag a shape's corner points one by one, insert them or delete them.",
        "body_en": """
<p>Select a shape and press <kbd>N</kbd> (or choose the “Node editing” tool). The shape now shows its nodes.</p>
<ul>
<li><strong>Drag a node:</strong> with the mouse. While dragging the node snaps to help points; <kbd>⇧</kbd> turns that off.</li>
<li><strong>Insert a node:</strong> double-click the line.</li>
<li><strong>Delete a node:</strong> select the node and press <kbd>Del</kbd>.</li>
<li><strong>Move with the arrow keys:</strong> selected nodes in small steps (<kbd>⇧</kbd>: ten times).</li>
</ul>
<p><kbd>N</kbd> or <kbd>Esc</kbd> ends node mode. With no shape selected the status line reports “Select a vector first, then press ‘N’”.</p>
<div class="hinweis"><p>Circles, rectangles and other basic shapes become free curves when node-edited. Dimensions that were tied to variables fall away – the shape then has no reference sizes any more.</p></div>
""",
        "body": """
<p>Wählen Sie eine Form und drücken Sie <kbd>N</kbd> (oder wählen Sie das Werkzeug „Knoten bearbeiten“). Die Form zeigt jetzt ihre Knoten.</p>
<ul>
<li><strong>Knoten ziehen:</strong> mit der Maus. Beim Ziehen rastet der Knoten an Hilfspunkten ein; <kbd>⇧</kbd> schaltet das ab.</li>
<li><strong>Knoten einfügen:</strong> Doppelklick auf die Linie.</li>
<li><strong>Knoten löschen:</strong> Knoten wählen und <kbd>Entf</kbd>.</li>
<li><strong>Verschieben mit den Pfeiltasten:</strong> gewählte Knoten in kleinen Schritten (<kbd>⇧</kbd>: zehnfach).</li>
</ul>
<p><kbd>N</kbd> oder <kbd>Esc</kbd> beendet den Knotenmodus. Ohne gewählte Form meldet die Statuszeile „Erst einen Vektor auswählen, dann ‚N‘ drücken“.</p>
<div class="hinweis"><p>Kreise, Rechtecke und andere Grundformen werden beim Knotenbearbeiten zu freien Kurven. Maße, die mit Variablen verbunden waren, fallen dabei weg – die Form hat danach keine Bezugsgrößen mehr.</p></div>
""",
    },
    {
        "slug": "versatz", "cat": C, "title": "Versatz",
        "title_en": "Offset",
        "lead": "Der Versatz erzeugt eine Kontur im festen Abstand – größer oder kleiner als das Original.",
        "lead_en": "Offset creates a contour at a fixed distance – larger or smaller than the original.",
        "body_en": """
<p>Select one or more shapes and open the “Offset vectors” tool (key <kbd>O</kbd>). In the form on the left you set:</p>
<ul>
<li><strong>Distance</strong> in millimetres,</li>
<li><strong>Outside</strong> (the new contour is larger) or <strong>Inside</strong> (smaller).</li>
</ul>
<p>The button in the form creates the new contour as an extra shape and selects it; the original stays. If the offset gives no shape – for example because the contour vanishes entirely inward – the status line reports it (“Offset gives no shape”).</p>
<div class="tipp"><p>A typical use: a border at a fixed distance from the board, or a contour that should be larger by the cutter radius.</p></div>
""",
        "body": """
<p>Wählen Sie eine oder mehrere Formen und öffnen Sie das Werkzeug „Vektoren versetzen“ (Taste <kbd>O</kbd>). Im Formular links stellen Sie ein:</p>
<ul>
<li><strong>Abstand</strong> in Millimetern,</li>
<li><strong>Außen</strong> (die neue Kontur ist größer) oder <strong>Innen</strong> (kleiner).</li>
</ul>
<p>Der Knopf im Formular erzeugt die neue Kontur als zusätzliche Form und wählt sie aus; das Original bleibt erhalten. Wenn der Versatz keine Form ergibt – zum Beispiel weil die Kontur nach innen ganz verschwindet –, meldet das die Statuszeile („Versatz ergibt keine Form“).</p>
<div class="tipp"><p>Typische Anwendung: ein Rahmen im festen Abstand zur Platte, oder eine Kontur, die um den Fräserradius größer sein soll.</p></div>
""",
    },
    {
        "slug": "spiegeln", "cat": C, "title": "Spiegeln",
        "title_en": "Mirror",
        "lead": "Spiegeln kehrt eine Form um ihre Mitte waagrecht oder senkrecht um.",
        "lead_en": "Mirror flips a shape about its centre, level or upright.",
        "body_en": """
<p>In the “Align and mirror” group choose <strong>Mirror horizontally</strong> or <strong>Mirror vertically</strong>, then click the shapes one after another: each is flipped about its own centre. A group is flipped as a whole. Text can’t be mirrored; convert it to curves first ([[in-kurven-umwandeln]]).</p>
""",
        "body": """
<p>Wählen Sie in der Gruppe „Ausrichten und Spiegeln“ <strong>Waagrecht spiegeln</strong> oder <strong>Senkrecht spiegeln</strong> und klicken Sie dann die Formen nacheinander an: Jede wird um ihre eigene Mitte umgeklappt. Eine Gruppe wird als Ganzes gespiegelt. Text lässt sich nicht spiegeln; wandeln Sie ihn dazu erst in Kurven um ([[in-kurven-umwandeln]]).</p>
""",
    },
    {
        "slug": "in-kurven-umwandeln", "cat": C, "title": "In Kurven umwandeln",
        "title_en": "Convert to curves",
        "lead": "Das Umwandeln macht aus Grundformen und Text freie Kurven, deren Knoten Sie bearbeiten können.",
        "lead_en": "Converting turns basic shapes and text into free curves whose nodes you can edit.",
        "body_en": """
<p>Choose <strong>Convert to curves</strong> (“Edit objects” group) and click the shapes or texts one after another. A circle becomes a curve of nodes, text becomes the outlines of the letters. After that everything can be shaped in [[knotenbearbeitung|node editing]] mode.</p>
<div class="hinweis"><p>Converted shapes no longer have dimension fields like “radius” or “text”, and variables on them are released. So if you still want to change the shape parametrically, convert it last.</p></div>
""",
        "body": """
<p>Wählen Sie <strong>In Kurven umwandeln</strong> (Gruppe „Objekte bearbeiten“) und klicken Sie die Formen oder Texte nacheinander an. Aus einem Kreis wird eine Kurve aus Knoten, aus Text die Umrisse der Buchstaben. Danach lässt sich alles im Modus [[knotenbearbeitung|Knoten bearbeiten]] formen.</p>
<div class="hinweis"><p>Umgewandelte Formen haben keine Maßfelder wie „Radius“ oder „Text“ mehr, und Variablen an ihnen werden gelöst. Wer die Form noch parametrisch ändern will, wandelt sie deshalb erst am Ende um.</p></div>
""",
    },
    {
        "slug": "boolesche-operationen", "cat": C, "title": "Boolesche Operationen",
        "title_en": "Boolean operations",
        "lead": "Vereinen, Abziehen und Schnittmenge setzen aus mehreren geschlossenen Formen eine neue zusammen.",
        "lead_en": "Union, subtract and intersect build a new shape from several closed shapes.",
        "body_en": """
<p>Select at least two closed shapes and in the “Boolean operations” group click one of the three buttons:</p>
<table>
<tr><th>Operation</th><th>Result</th></tr>
<tr><td><strong>Union</strong></td><td>One shape covering all selected areas.</td></tr>
<tr><td><strong>Subtract</strong></td><td>The shape selected first, with all others subtracted from it.</td></tr>
<tr><td><strong>Intersect</strong></td><td>Only the area all selected shapes have in common.</td></tr>
</table>
<p>The original shapes are replaced by the result. With <kbd>⌘Z</kbd> you undo the step.</p>
<div class="tipp"><p>For “Subtract” the order matters: select the base shape first (the board, for example), then the cut-outs with <kbd>⇧</kbd> + click.</p></div>
""",
        "body": """
<p>Wählen Sie mindestens zwei geschlossene Formen und klicken Sie in der Gruppe „Boolesche Operationen“ auf eine der drei Schaltflächen:</p>
<table>
<tr><th>Operation</th><th>Ergebnis</th></tr>
<tr><td><strong>Vereinen</strong></td><td>Eine Form, die alle gewählten Flächen umfasst.</td></tr>
<tr><td><strong>Abziehen</strong></td><td>Die zuerst gewählte Form, von der alle anderen abgezogen werden.</td></tr>
<tr><td><strong>Schnittmenge</strong></td><td>Nur der Bereich, den alle gewählten Formen gemeinsam haben.</td></tr>
</table>
<p>Die ursprünglichen Formen werden durch das Ergebnis ersetzt. Mit <kbd>⌘Z</kbd> machen Sie den Schritt rückgängig.</p>
<div class="tipp"><p>Bei „Abziehen“ kommt es auf die Reihenfolge an: Wählen Sie zuerst die Grundform (zum Beispiel die Platte), dann mit <kbd>⇧</kbd> + Klick die Ausschnitte.</p></div>
""",
    },
    {
        "slug": "kopieren-einfuegen", "cat": C, "title": "Kopieren, Einfügen und Duplizieren",
        "title_en": "Copy, paste and duplicate",
        "lead": "Formen lassen sich kopieren und einfügen – samt ihrer Werkzeugwege und der Bedingungen zwischen ihnen.",
        "lead_en": "Shapes can be copied and pasted – with their toolpaths and the constraints between them.",
        "body_en": """
<table>
<tr><th>Command</th><th>Key</th><th>Effect</th></tr>
<tr><td>Copy</td><td><kbd>⌘C</kbd></td><td>puts the selection on the clipboard</td></tr>
<tr><td>Cut</td><td><kbd>⌘X</kbd></td><td>copies and deletes</td></tr>
<tr><td>Paste</td><td><kbd>⌘V</kbd></td><td>pastes the copy</td></tr>
<tr><td>Duplicate</td><td><kbd>⌘D</kbd></td><td>copies and pastes in one step</td></tr>
<tr><td>Delete</td><td><kbd>Del</kbd></td><td>removes the selection</td></tr>
</table>
<p>All commands are also in the <em>Edit</em> menu. On Windows and Linux <kbd>Ctrl</kbd> applies instead of <kbd>⌘</kbd>.</p>
<div class="neu-box"><p>When copying, CncCraft takes along what hangs on the shapes:</p>
<ul>
<li><strong>Toolpaths:</strong> if a shape belongs to a toolpath, a matching toolpath is made for the copy when pasting.</li>
<li><strong>Constraints:</strong> distance and level/upright constraints are copied only if all shapes they connect are part of the copy.</li>
</ul></div>
<p>Shapes can only be pasted into a document of the same unit: their formulas are written in the unit they come from ([[neuer-job]]). Pasting from an inch document into a millimetre document (or the other way round) does nothing, and a window says why.</p>
<p>Hold <kbd>⌥</kbd> or <kbd>⌃</kbd> while moving and a copy is made at the destination.</p>
""",
        "body": """
<table>
<tr><th>Befehl</th><th>Taste</th><th>Wirkung</th></tr>
<tr><td>Kopieren</td><td><kbd>⌘C</kbd></td><td>legt die Auswahl in die Zwischenablage</td></tr>
<tr><td>Ausschneiden</td><td><kbd>⌘X</kbd></td><td>kopiert und löscht</td></tr>
<tr><td>Einfügen</td><td><kbd>⌘V</kbd></td><td>fügt die Kopie ein</td></tr>
<tr><td>Duplizieren</td><td><kbd>⌘D</kbd></td><td>kopiert und fügt in einem Schritt ein</td></tr>
<tr><td>Löschen</td><td><kbd>Entf</kbd></td><td>entfernt die Auswahl</td></tr>
</table>
<p>Alle Befehle stehen auch im Menü <em>Bearbeiten</em>. Auf Windows und Linux gilt <kbd>Strg</kbd> statt <kbd>⌘</kbd>.</p>
<div class="neu-box"><p>CncCraft nimmt beim Kopieren mit, was an den Formen hängt:</p>
<ul>
<li><strong>Werkzeugwege:</strong> Gehört eine Form zu einem Werkzeugweg, entsteht beim Einfügen ein entsprechender Werkzeugweg für die Kopie.</li>
<li><strong>Bedingungen:</strong> Abstands- und Waagrecht/Senkrecht-Bedingungen werden nur mitkopiert, wenn alle Formen, die sie verbinden, Teil der Kopie sind.</li>
</ul></div>
<p>Formen lassen sich nur in ein Dokument derselben Einheit einfügen: Ihre Formeln sind in der Einheit geschrieben, aus der sie kommen ([[neuer-job]]). Einfügen aus einem Zoll-Dokument in ein Millimeter-Dokument (oder umgekehrt) fügt nichts ein, ein Fenster sagt warum.</p>
<p>Wenn Sie beim Verschieben <kbd>⌥</kbd> oder <kbd>⌃</kbd> halten, entsteht eine Kopie am Zielort.</p>
""",
        "neu": True,
    },
    {
        "slug": "einrasten", "cat": C, "title": "Einrasten",
        "title_en": "Snapping",
        "lead": "Beim Zeichnen und Verschieben rastet der Zeiger an Hilfspunkten ein, damit alles genau sitzt.",
        "lead_en": "While drawing and moving, the pointer snaps to help points so everything sits exactly.",
        "body_en": """
<p>While moving a shape, CncCraft lines it up on the other shapes and groups with three snap
methods. Each has its own button in the header, in the <strong>Snapping</strong> group, and you
turn them on and off on their own or all together:</p>
<ul>
<li><strong>Snap to geometry (bounding box)</strong> – the moved shape's bounding box lines up with
the edges, corners and nodes of other shapes and whole groups. X and Y line up on their own, so a
shape far to the side can still sit at the same height as another. A dashed line through the caught
edge shows the alignment.</li>
<li><strong>Snap to centre</strong> – the centre of the shape lines up on the centre of another
shape or group.</li>
<li><strong>Snap to equal gap</strong> – the shape takes the same gap to a neighbour as another pair
of shapes has between them (equal spacing). The matching distance is drawn as a labelled arrow, both
for the gap you have chosen and for the reference gap it matched.</li>
</ul>
<p>Only the elements and groups on the sheet are snap anchors – the workpiece itself is not.</p>
<h2>While drawing</h2>
<p>With a drawing tool the pointer snaps to the <strong>corners and centres</strong> of existing
shapes and, separately, to the <strong>grid</strong>. A small marker and a hint beside the pointer
name what it caught.</p>
<h2>Settings</h2>
<p>The three snap buttons sit in the <strong>Snapping</strong> group; <strong>Snap to grid</strong>
is in the <strong>Decoration</strong> group. Hold <kbd>⇧</kbd> while dragging and nothing snaps. The
grid snaps with its spacing in millimetres and the angle step while drawing a line goes from 0° up
to 90°.</p>
<div class="pilot-box"><p><strong>Pilot feature.</strong> The three snap methods and their guide
lines are new in CncCraft and still being refined; please report anything that looks off.</p></div>
<div class="neu-box"><p>The grid is only visible while <strong>Snap to grid</strong> is on – what you
see is what snaps. In addition, moved shapes snap to [[hilfslinien|construction lines]]: with an edge
or their centre, and the line colours the shape red while it would snap.</p></div>
""",
        "body": """
<p>Beim Verschieben einer Form richtet CncCraft sie mit drei Einrast-Methoden an den anderen Formen
und Gruppen aus. Jede hat einen eigenen Schalter in der Kopfleiste, in der Gruppe
<strong>Einrasten</strong>, und lässt sich einzeln oder gemeinsam ein- und ausschalten:</p>
<ul>
<li><strong>An Geometrie einrasten (Bounding-Box)</strong> – die Bounding-Box der Form richtet sich
an Kanten, Ecken und Knoten anderer Formen und ganzer Gruppen aus. X und Y rasten getrennt ein, so
kann eine weit entfernte Form trotzdem auf gleicher Höhe wie eine andere sitzen. Eine gestrichelte
Linie durch die eingerastete Kante zeigt die Ausrichtung.</li>
<li><strong>An Mitte einrasten</strong> – die Mitte der Form rastet auf die Mitte einer anderen Form
oder Gruppe.</li>
<li><strong>An gleichen Abstand einrasten</strong> – die Form nimmt denselben Abstand zu einem
Nachbarn an, den zwei andere Formen zueinander haben (gleicher Abstand). Der passende Abstand wird
als beschrifteter Pfeil gezeichnet – sowohl der gewählte Abstand als auch der Referenzabstand, an
den er angeglichen wurde.</li>
</ul>
<p>Einrastanker sind nur die Elemente und Gruppen auf dem Blatt – das Werkstück selbst nicht.</p>
<h2>Beim Zeichnen</h2>
<p>Mit einem Zeichenwerkzeug rastet der Zeiger an den <strong>Ecken und Mitten</strong> bestehender
Formen und, getrennt davon, am <strong>Raster</strong> ein. Eine kleine Markierung und ein Hinweis
neben dem Zeiger nennen, woran er gerade einrastet.</p>
<h2>Einstellen</h2>
<p>Die drei Einrast-Schalter liegen in der Gruppe <strong>Einrasten</strong>; <strong>Am Raster
einrasten</strong> liegt in der Gruppe <strong>Dekoration</strong>. Mit gedrückter <kbd>⇧</kbd>-Taste
beim Ziehen rastet nichts ein. Das Raster rastet mit seinem Abstand in Millimetern, und der
Winkelschritt beim Zeichnen einer Linie reicht von 0° bis 90°.</p>
<div class="pilot-box"><p><strong>Pilot-Funktion.</strong> Die drei Einrast-Methoden und ihre
Hilfslinien sind neu in CncCraft und werden noch verfeinert; bitte melden, wenn etwas unstimmig
wirkt.</p></div>
<div class="neu-box"><p>Das Raster ist nur zu sehen, solange <strong>Am Raster einrasten</strong> an
ist – was man sieht, rastet auch ein. Zusätzlich rasten verschobene Formen an
[[hilfslinien|Hilfslinien]] ein: mit einer Kante oder ihrer Mitte, und die Linie färbt die Form rot,
solange sie einrasten würde.</p></div>
""",
    },
    {
        "slug": "eigenschaften-masse", "cat": C, "title": "Maße und Eigenschaften",
        "title_en": "Dimensions and properties",
        "lead": "Jede Form hat Maßfelder, in die Sie Zahlen, Formeln oder Variablen eintippen.",
        "lead_en": "Every shape has dimension fields where you type numbers, formulas or variables.",
        "body_en": """
<p>The fields appear in the [[transformieren|Transform objects]] form and – with a shape selected and <kbd>Enter</kbd> pressed – right at the shape.</p>
<table>
<tr><th>Shape</th><th>Fields</th></tr>
<tr><td>Rectangle</td><td>Centre X, Centre Y, Width, Height, Corner radius</td></tr>
<tr><td>Circle</td><td>Centre X, Centre Y, Radius</td></tr>
<tr><td>Ellipse</td><td>Centre X, Centre Y, Width, Height</td></tr>
<tr><td>Polygon</td><td>Centre X, Centre Y, Radius, Corners</td></tr>
<tr><td>Text</td><td>Centre X, Centre Y, Text, Height</td></tr>
<tr><td>Curve (polyline)</td><td>Number of points, closed or open, contours</td></tr>
</table>
<h2>Entry</h2>
<ul>
<li>The decimal mark is the comma or the point.</li>
<li><kbd>Tab</kbd>, <kbd>↑</kbd> and <kbd>↓</kbd> switch between fields; <kbd>Enter</kbd> accepts, <kbd>Esc</kbd> cancels.</li>
<li>The fields do maths: <code>300/2 - 12</code> or <code>breite/2</code> is a valid entry ([[formeln-in-feldern]]).</li>
<li>Values must be greater than zero where a dimension requires it (a radius, for example).</li>
<li>A size or a middle you type is held from then on, like one set with the [[abstand-bemassen|dimension tool]]: a typed width or height fixes that side, a typed <strong>Centre X</strong> or <strong>Centre Y</strong> becomes a distance from the board's left or bottom edge to the middle of the shape, drawn as a dimension line. The field then shows its formula, for example <code>ƒ platte_b / 2 = 150 mm</code>. Delete the dimension line and the shape is free again. On an arc, a polygon and a text the middle stays a plain number.</li>
</ul>
""",
        "body": """
<p>Die Felder erscheinen im Formular [[transformieren|Objekte transformieren]] und – bei gewählter Form und gedrückter <kbd>Enter</kbd>-Taste – direkt an der Form.</p>
<table>
<tr><th>Form</th><th>Felder</th></tr>
<tr><td>Rechteck</td><td>Mitte X, Mitte Y, Breite, Höhe, Eckradius</td></tr>
<tr><td>Kreis</td><td>Mitte X, Mitte Y, Radius</td></tr>
<tr><td>Ellipse</td><td>Mitte X, Mitte Y, Breite, Höhe</td></tr>
<tr><td>Polygon</td><td>Mitte X, Mitte Y, Radius, Ecken</td></tr>
<tr><td>Text</td><td>Mitte X, Mitte Y, Text, Höhe</td></tr>
<tr><td>Kurve (Polylinie)</td><td>Punktzahl, geschlossen oder offen, Konturen</td></tr>
</table>
<h2>Eingabe</h2>
<ul>
<li>Als Dezimalzeichen gilt das Komma oder der Punkt.</li>
<li><kbd>Tab</kbd>, <kbd>↑</kbd> und <kbd>↓</kbd> wechseln zwischen den Feldern; <kbd>Enter</kbd> übernimmt, <kbd>Esc</kbd> bricht ab.</li>
<li>Die Felder rechnen: <code>300/2 - 12</code> oder <code>breite/2</code> ist eine gültige Eingabe ([[formeln-in-feldern]]).</li>
<li>Werte müssen größer als null sein, wo ein Maß das verlangt (zum Beispiel ein Radius).</li>
<li>Ein eingetipptes Maß oder eine eingetippte Mitte gilt von da an, wie mit dem [[abstand-bemassen|Bemaßungswerkzeug]] gesetzt: Eine getippte Breite oder Höhe legt diese Seite fest, eine getippte <strong>Mitte X</strong> oder <strong>Mitte Y</strong> wird ein Abstand vom linken oder unteren Plattenrand zur Mitte der Form, gezeichnet als Maßlinie. Das Feld zeigt dann seine Formel, zum Beispiel <code>ƒ platte_b / 2 = 150 mm</code>. Löschen Sie die Maßlinie, ist die Form wieder frei. Bei Bogen, Vieleck und Text bleibt die Mitte eine reine Zahl.</li>
</ul>
""",
    },
    {
        "slug": "spline", "cat": C, "title": "Spline zeichnen",
        "title_en": "Draw a spline",
        "lead": "Eine weiche Kurve durch die Punkte, die Sie anklicken.",
        "lead_en": "A smooth curve through the points you click.",
        "neu": True,
        "body_en": """
<p>The <strong>Spline</strong> tool (key <kbd>P</kbd>) lays a smooth curve through every point you click. A double-click or <kbd>Enter</kbd> finishes it; a click on the first point closes it into a closed shape that can be cleared as a [[taschen-werkzeugweg|pocket]], for example.</p>
<p>The points can then be moved with [[knotenbearbeitung|node editing]]; the curve stays smooth.</p>
""",
        "body": """
<p>Das Werkzeug <strong>Spline</strong> (Taste <kbd>P</kbd>) legt eine glatte Kurve durch jeden Punkt, den Sie anklicken. Ein Doppelklick oder <kbd>Enter</kbd> beendet sie; ein Klick auf den ersten Punkt schließt sie zu einer geschlossenen Form, die sich zum Beispiel als [[taschen-werkzeugweg|Tasche]] ausräumen lässt.</p>
<p>Die Punkte lassen sich danach mit der [[knotenbearbeitung]] verschieben; die Kurve bleibt dabei weich.</p>
""",
    },
    {
        "slug": "kontur-scannen", "cat": C, "title": "Kontur scannen", "neu": True,
        "title_en": "Scan outline",
        "lead": "Den Umriss eines Gegenstands mit der Kamera holen, in Originalgröße – etwa für ein Shadowboard.",
        "lead_en": "Take an object’s outline with the camera, true to size – for a shadow board, say.",
        "body_en": """
<p><strong>Scan outline</strong> (next to the DXF and SVG import) takes the outline of anything flat enough to lie on a sheet of paper – a tool, a template, a part – with a webcam: the object lies on a printed sheet, the camera looks down on it, and one click puts the outline into the drawing. A <strong>shadow board</strong>, holding every tool in a pocket of its own shape, is the classic use.</p>
<p>The window leads through two steps.</p>
<h2>1. Setting up</h2>
<p>The first page says what it is for and shows how it is set up: the camera on an arm, <strong>40–60 cm above the table, looking straight down</strong>, so that the whole sheet is in the picture.</p>
<ol>
<li>Click <strong>calibration sheet</strong> in the text (the link with the download mark): it opens as a PDF in the system’s viewer (Preview on a Mac); print it from there at <strong>actual size (100 %)</strong>. Measure the 100 mm bar: if it is not 100 mm, the printer scaled the page.</li>
<li>Fix the camera as in the picture.</li>
<li>Lay <strong>one object</strong> on the sheet, near the light grey cross in the middle. The markers round the edge must stay free.</li>
</ol>
<p><strong>Start camera</strong> leads to the scan; the camera only runs from there on.</p>
<h2>2. Scan</h2>
<p>The picture of the set-up stays at the bottom right while scanning.</p>
<p>The markers tell where the sheet lies and how large a millimetre is: the slant of the camera and the bending of its lens are worked out from them, so the outline comes out in millimetres. About ±1 mm is to be expected with a webcam; the window shows how many millimetres a pixel covers.</p>
<p>Once the sheet is found, the window shows it straight from above with the outline found on it and its width and height. The <strong>Threshold</strong> takes effect at once: darker is object, lighter is paper. Raise it when bright parts of the object are missing, lower it when shadows are taken along.</p>
<p><strong>Capture</strong> holds a still picture, the mean of a few against the camera’s noise. On it there is just one outline, a Bezier path of straight lines and curves with a dot at each of its points; an edge that is round all the way – a drilled hole, say – is shown as a circle, with a cross at its centre and its diameter (⌀). Everything you do from now on works on this outline as it is:</p>
<table>
<tr><th>Slider</th><th>Effect</th></tr>
<tr><td><strong>Minimum area</strong></td><td>Smaller holes drop out: crumbs, dust, the rest of a shadow.</td></tr>
<tr><td><strong>Smoothing</strong></td><td>Jags shorter than this go; corners become round.</td></tr>
<tr><td><strong>Rotation</strong></td><td>Turns the picture with the outline in case the object did not lie straight. It only turns: no point moves on the object, none drops out.</td></tr>
<tr><td><strong>Simplify</strong></td><td>What is nearly straight becomes straight, what is nearly round an arc, an edge round all the way a circle; the value is how far the path may be off at most.</td></tr>
</table>
<p>A slider works when you let go of it, on the outline with all its changes – points dragged and taken out too. Moving it back brings nothing back that was smoothed, simplified or dropped already; that is what undo is for.</p>
<p>A right click in a hole takes it out, a second one brings it back. A right click on a point of the outline takes the point out: its two neighbours stay where they are and are joined with a straight line. A point can also be dragged elsewhere; the pieces on either side follow it. A click on a point chooses it and shows its handles; dragging a handle bends the path there (on a smooth point the handle across turns with it). A double click makes a corner a Bezier point – its handles lie along the line between its neighbours – and a Bezier point a corner again. A left click on a straight edge turns the picture until the edge lies level or upright. <kbd>⌘Z</kbd> (on Windows and Linux <kbd>Ctrl+Z</kbd>) undoes the last change in the window, one after the other; the drawing’s undo is not touched by it. <strong>Import</strong> puts the outline into the middle of the drawing exactly as shown: each edge a shape of its own – a Bezier path with the same points and handles, or a circle – all of them selected.</p>
<p>Scrolling over the picture zooms it toward the pointer – with the mouse wheel, a mouse or two fingers on the trackpad – and so does pinching. Dragging moves it. Unlike in the drawing, scrolling does not move the picture here and needs no <kbd>⌘</kbd>: mostly the picture is seen whole, and then there is nothing to move. The picture’s bottom right says so too. Clicks work in the zoomed picture as before. <strong>Fit view</strong> at its top right shows it whole again.</p>
<h2>As a plugin</h2>
<p>With <strong>Save as plugin</strong> and a name, the outline becomes a [[plugins|plugin]] without values: it is in the plugin list for every drawing, can be moved, turned and mirrored, and always keeps the size of the object. Without it, the outer edge and each hole are ordinary shapes that can be edited like any other.</p>
<div class="tipp"><p>Air round the object comes from an [[versatz|offset]] afterwards, finger holes from a circle joined with <em>Union</em>. A tall object looks a little larger towards the edge of the picture – lay it in the middle.</p></div>
""",
        "body": """
<p><strong>Kontur scannen</strong> (neben dem DXF- und SVG-Import) holt den Umriss von allem, was flach genug auf einem Blatt Papier liegt – ein Werkzeug, eine Schablone, ein Bauteil – mit einer Webcam: Der Gegenstand liegt auf einem gedruckten Blatt, die Kamera schaut von oben darauf, und ein Klick legt den Umriss in die Zeichnung. Klassisch ist ein <strong>Shadowboard</strong>, das jedes Werkzeug in einer Tasche seiner eigenen Form hält.</p>
<p>Das Fenster führt in zwei Schritten.</p>
<h2>1. Einrichten</h2>
<p>Die erste Seite sagt, wofür es da ist, und zeigt den Aufbau: die Kamera an einem Arm, <strong>40–60 cm über dem Tisch, senkrecht nach unten</strong>, sodass das ganze Blatt im Bild ist.</p>
<ol>
<li>Im Text auf <strong>Kalibrierblatt</strong> klicken (der Link mit dem Download-Zeichen): Es öffnet sich als PDF im Programm des Systems (auf dem Mac in Vorschau); von dort in <strong>Originalgröße (100 %)</strong> drucken. Den 100-mm-Strich nachmessen: Ist er nicht 100 mm lang, hat der Drucker die Seite skaliert.</li>
<li>Die Kamera wie im Bild aufstellen.</li>
<li><strong>Einen Gegenstand</strong> auf das Blatt legen, nahe dem hellgrauen Kreuz in der Mitte. Die Marker am Rand bleiben frei.</li>
</ol>
<p><strong>Kamera starten</strong> führt zum Scan; erst ab dort läuft die Kamera.</p>
<h2>2. Scannen</h2>
<p>Das Bild vom Aufbau bleibt beim Scannen unten rechts stehen.</p>
<p>Die Marker sagen, wo das Blatt liegt und wie groß ein Millimeter ist: Schräglage der Kamera und Verzeichnung ihrer Linse werden daraus herausgerechnet, der Umriss kommt in Millimetern. Mit einer Webcam ist etwa ±1 mm zu erwarten; das Fenster zeigt, wie viele Millimeter ein Pixel abdeckt.</p>
<p>Sobald das Blatt erkannt ist, zeigt das Fenster es gerade von oben, mit dem gefundenen Umriss und seiner Breite und Höhe. Die <strong>Schwelle</strong> wirkt sofort: Dunkler ist Gegenstand, heller ist Papier. Höher nehmen, wenn helle Stellen des Gegenstands fehlen; niedriger, wenn Schatten mitgenommen werden.</p>
<p><strong>Erfassen</strong> hält ein Standbild fest, das Mittel aus einigen Bildern gegen das Rauschen der Kamera. Darauf gibt es nur noch einen Umriss, einen Bezier-Pfad aus geraden Linien und Kurven mit einem Punkt an jeder seiner Stellen; ein Rand, der ganz rund ist – etwa eine Bohrung –, wird als Kreis gezeigt, mit einem Kreuz in der Mitte und seinem Durchmesser (⌀). Alles, was Sie nun tun, wirkt auf diesen Umriss, wie er gerade ist:</p>
<table>
<tr><th>Regler</th><th>Wirkung</th></tr>
<tr><td><strong>Minimale Fläche</strong></td><td>Kleinere Löcher fallen heraus: Krümel, Staub, Reste eines Schattens.</td></tr>
<tr><td><strong>Glättung</strong></td><td>Zacken, die kürzer sind, verschwinden; Ecken werden rund.</td></tr>
<tr><td><strong>Drehung</strong></td><td>Dreht das Bild mit dem Umriss, falls der Gegenstand nicht gerade lag. Es dreht nur: Kein Punkt verschiebt sich auf dem Gegenstand, keiner fällt weg.</td></tr>
<tr><td><strong>Vereinfachen</strong></td><td>Was fast gerade ist, wird gerade, was fast rund ist, ein Bogen, ein ganz runder Rand ein Kreis; der Wert ist, wie weit der Pfad höchstens abweichen darf.</td></tr>
</table>
<p>Ein Regler wirkt, sobald Sie ihn loslassen, auf den Umriss mit allen Änderungen – auch mit gezogenen und entfernten Punkten. Zurückschieben holt nichts zurück, was schon geglättet, vereinfacht oder herausgefallen ist; dafür gibt es Rückgängig.</p>
<p>Ein Rechtsklick in ein Loch nimmt es heraus, ein zweiter holt es zurück. Ein Rechtsklick auf einen Punkt des Umrisses nimmt den Punkt heraus: Seine beiden Nachbarn bleiben, wo sie sind, und werden mit einer geraden Linie verbunden. Ein Punkt lässt sich auch an eine andere Stelle ziehen; die Stücke zu beiden Seiten folgen ihm. Ein Klick auf einen Punkt wählt ihn und zeigt seine Griffe; einen Griff ziehen biegt den Pfad dort (an einem glatten Punkt dreht sich der gegenüberliegende Griff mit). Ein Doppelklick macht einen Eckpunkt zum Bezier-Punkt – seine Griffe liegen entlang der Linie zwischen seinen Nachbarn – und einen Bezier-Punkt wieder zum Eckpunkt. Ein Linksklick auf eine gerade Kante dreht das Bild, bis sie waagerecht oder senkrecht liegt. <kbd>⌘Z</kbd> (unter Windows und Linux <kbd>Strg+Z</kbd>) nimmt die letzte Änderung im Fenster zurück, eine nach der anderen; das Rückgängig der Zeichnung bleibt davon unberührt. <strong>Importieren</strong> legt den Umriss genau so, wie er gezeigt wird, in die Mitte der Zeichnung: jeder Rand eine eigene Form – ein Bezier-Pfad mit denselben Punkten und Griffen oder ein Kreis –, alle ausgewählt.</p>
<p>Scrollen über dem Bild zoomt es zum Mauszeiger hin – mit dem Mausrad, mit der Maus oder mit zwei Fingern auf dem Trackpad –, ebenso das Zusammen- oder Auseinanderziehen zweier Finger. Ziehen verschiebt es. Anders als in der Zeichnung verschiebt Scrollen hier nicht und braucht kein <kbd>⌘</kbd>: Meist ist das ganze Bild zu sehen, und dann gibt es nichts zu verschieben. Unten rechts im Bild steht das auch. Klicks wirken im gezoomten Bild wie sonst. <strong>Ganze Ansicht</strong> oben rechts im Bild zeigt es wieder ganz.</p>
<h2>Als Plugin</h2>
<p>Mit <strong>Als Plugin speichern</strong> und einem Namen wird der Umriss ein [[plugins|Plugin]] ohne Werte: Es steht in der Plugin-Liste für jede Zeichnung bereit, lässt sich verschieben, drehen und spiegeln und behält immer die Größe des Gegenstands. Ohne das Häkchen sind der äußere Rand und jedes Loch normale Formen, die sich wie jede andere bearbeiten lassen.</p>
<div class="tipp"><p>Luft um den Gegenstand gibt danach ein [[versatz|Versatz]], Griffmulden ein Kreis, mit <em>Vereinen</em> angefügt. Ein hoher Gegenstand wirkt zum Bildrand hin etwas größer – deshalb in die Mitte legen.</p></div>
""",
    },
    {
        "slug": "vektoren-trennen-verbinden", "cat": C, "title": "Vektoren trennen, löschen und verbinden",
        "title_en": "Trim, delete and join vectors",
        "lead": "Vektoren an Kreuzungen teilen, einzelne Stücke entfernen und offene Enden verbinden.",
        "lead_en": "Split vectors at crossings, remove individual pieces and join open ends.",
        "body_en": """
<table>
<tr><th>Tool</th><th>How it works</th></tr>
<tr><td><strong>Trim</strong> (<kbd>T</kbd>)</td><td>Click a vector: it is split at every crossing with other vectors.</td></tr>
<tr><td><strong>Delete vector</strong></td><td>Click a vector or a trimmed piece: it is removed. So you can take away overhanging ends after trimming.</td></tr>
<tr><td><strong>Connect</strong></td><td>Click two points one after another: they are joined with a line. Click both ends of a polyline and it closes. A soft curve instead of a straight line is drawn by the [[uebergang|blend]].</td></tr>
<tr><td><strong>Unite lines</strong></td><td>Select the vectors and set the distance: ends lying closer together than that merge into one point midway between them, and the pieces become one shape. A single shape whose two ends nearly meet – common in imported DXF or SVG files – closes this way, so it can be pocketed.</td></tr>
</table>
<div class="tipp"><p>You need closed vectors for [[taschen-werkzeugweg|pockets]], [[profil-werkzeugweg|profiles]] and [[ausschnitt-werkzeugweg|cut-outs]]; open lines are cut with [[nut-werkzeugweg|slots]].</p></div>
""",
        "body": """
<table>
<tr><th>Werkzeug</th><th>So geht es</th></tr>
<tr><td><strong>Trennen</strong> (<kbd>T</kbd>)</td><td>Einen Vektor anklicken: Er wird an jeder Kreuzung mit anderen Vektoren geteilt.</td></tr>
<tr><td><strong>Vektor löschen</strong></td><td>Einen Vektor oder ein getrenntes Stück anklicken: Es wird entfernt. So lassen sich überstehende Enden nach dem Trennen wegnehmen.</td></tr>
<tr><td><strong>Verbinden</strong></td><td>Zwei Punkte nacheinander anklicken: Sie werden mit einer Linie verbunden. Klicken Sie beide Enden eines Linienzugs an, wird er geschlossen. Eine weiche Kurve statt einer geraden Linie zieht der [[uebergang|Übergang]].</td></tr>
<tr><td><strong>Zusammenfügen</strong></td><td>Die Vektoren auswählen und den Abstand einstellen: Enden, die näher beieinander liegen, verschmelzen zu einem Punkt in ihrer Mitte, und die Stücke werden eine Form. Auch eine einzelne Form, deren Enden fast aufeinandertreffen – oft bei importierten DXF- oder SVG-Dateien –, schließt sich so und lässt sich als Tasche fräsen.</td></tr>
</table>
<div class="tipp"><p>Geschlossene Vektoren brauchen Sie für [[taschen-werkzeugweg|Taschen]], [[profil-werkzeugweg|Profile]] und [[ausschnitt-werkzeugweg|Ausschnitte]]; offene Linien fräsen Sie mit [[nut-werkzeugweg|Nuten]].</p></div>
""",
    },
    {
        "slug": "uebergang", "cat": C, "title": "Übergang",
        "title_en": "Blend",
        "lead": "Ein Übergang verbindet zwei Punkte mit einer weichen Kurve, die die Linien ohne Knick fortsetzt.",
        "lead_en": "A blend joins two points with a soft curve that carries the lines on without a kink.",
        "neu": True,
        "body_en": """
<p>The tool <strong>Blend</strong> sits with <em>Trim</em>, <em>Connect</em> and <em>Unite lines</em>. It works like [[vektoren-trennen-verbinden|Connect]], but draws a curve instead of a straight line.</p>
<h2>Using it</h2>
<ol>
<li>Click an <strong>open end</strong> of a line.</li>
<li>Click a second point:
<ul>
<li>another open end: the curve joins both lines, which become one [[spline]];</li>
<li>the other end of the same line: the line closes smoothly;</li>
<li>any other point: the curve runs there.</li>
</ul></li>
</ol>
<p>The curve leaves the first line in the direction it runs and arrives at the second the way that one goes on, so there is no corner where they meet. The points snap as when drawing ([[einrasten]]).</p>
""",
        "body": """
<p>Das Werkzeug <strong>Übergang</strong> liegt bei <em>Trennen</em>, <em>Verbinden</em> und <em>Zusammenfügen</em>. Es arbeitet wie [[vektoren-trennen-verbinden|Verbinden]], zieht aber statt einer geraden Linie eine Kurve.</p>
<h2>Bedienen</h2>
<ol>
<li>Klicken Sie ein <strong>offenes Ende</strong> einer Linie an.</li>
<li>Klicken Sie einen zweiten Punkt an:
<ul>
<li>ein anderes offenes Ende: Die Kurve verbindet beide Linien, sie werden zu einem [[spline|Spline]];</li>
<li>das andere Ende derselben Linie: Die Linie schließt sich weich;</li>
<li>einen beliebigen anderen Punkt: Die Kurve läuft dorthin.</li>
</ul></li>
</ol>
<p>Die Kurve verlässt die erste Linie in ihrer Richtung und kommt an der zweiten so an, wie diese weiterläuft – dort, wo sie sich treffen, entsteht keine Ecke. Die Punkte rasten ein wie beim Zeichnen ([[einrasten]]).</p>
""",
    },
    {
        "slug": "ecken-abrunden", "cat": C, "title": "Ecken abrunden und Ohren",
        "title_en": "Round corners and ears",
        "lead": "Ecken mit einem Radius abrunden oder als „Ohr“ ausfräsen, damit Teile ineinander passen.",
        "lead_en": "Round corners with a radius or cut an “ear” so parts fit into one another.",
        "body_en": """
<p>A round cutter cannot mill a sharp inside corner. Two tools handle this; a new corner gets a radius of 3 mm, which you change afterwards on its label. To cut a corner off straight, use the [[fase|chamfer]].</p>
<table>
<tr><th>Tool</th><th>Effect</th></tr>
<tr><td><strong>Fillet</strong></td><td>Click a corner: it is rounded with the radius.</td></tr>
<tr><td><strong>Dog-bone</strong></td><td>Click a corner: an arc is added around the corner point (dog-bone) so the cutter reaches fully into the corner and a square counterpart fits in.</td></tr>
</table>
<h2>Changing the radius later</h2>
<p>At every rounded corner a label shows the radius, for example <code>R5</code>. <strong>Long-press</strong> opens it for typing – like any dimension field with [[formeln-in-feldern|formulas]] and [[variablen|variables]] (it then shows <code>R ƒfraeser/2</code>, for example). Clear the field and press <kbd>Enter</kbd> and the rounding disappears again.</p>
""",
        "body": """
<p>Ein runder Fräser kann keine scharfe Innenecke fräsen. Dafür gibt es zwei Werkzeuge; eine neue Ecke bekommt 3 mm Radius, den Sie danach an ihrem Schild ändern. Eine Ecke gerade abschneiden können Sie mit der [[fase|Fase]].</p>
<table>
<tr><th>Werkzeug</th><th>Wirkung</th></tr>
<tr><td><strong>Abrunden</strong></td><td>Eine Ecke anklicken: Sie wird mit dem Radius gerundet.</td></tr>
<tr><td><strong>Ohr</strong></td><td>Eine Ecke anklicken: Um den Eckpunkt kommt ein Kreisbogen (Dog-Bone), damit der Fräser ganz in die Ecke reicht und ein eckiges Gegenstück hineinpasst.</td></tr>
</table>
<h2>Radius später ändern</h2>
<p>An jeder gerundeten Ecke steht ein Schild mit dem Radius, zum Beispiel <code>R5</code>. <strong>Lange drücken</strong> öffnet es zum Eintippen – wie jedes Maßfeld mit [[formeln-in-feldern|Formeln]] und [[variablen|Variablen]] (dann steht dort zum Beispiel <code>R ƒfraeser/2</code>). Leeren Sie das Feld und drücken Sie <kbd>Enter</kbd>, verschwindet die Rundung wieder.</p>
""",
    },
    {
        "slug": "fase", "cat": C, "title": "Fase",
        "title_en": "Chamfer",
        "lead": "Eine Fase schneidet eine Ecke gerade ab, entlang beider Kanten gleich weit.",
        "lead_en": "A chamfer cuts a corner off straight, the same length back along both edges.",
        "neu": True,
        "body_en": """
<p>The tool <strong>Chamfer</strong> sits next to <em>Fillet</em> and <em>Dog-bone</em> ([[ecken-abrunden]]).</p>
<h2>Using it</h2>
<p>Click a corner of a polyline, rectangle or polygon: it is cut off straight, the same length back along each edge. A new chamfer is 3 mm long.</p>
<h2>Changing it later</h2>
<p>At every chamfered corner a label shows the length, for example <code>F3</code>. <strong>Long-press</strong> it to type another one – like every size field with [[formeln-in-feldern|formulas]] and [[variablen|variables]]. Empty the field and press <kbd>Enter</kbd>, and the corner is sharp again.</p>
<p>The corner point itself stays: the chamfer can be changed or taken away at any time, and [[abstand-bemassen|distances]] to the corner keep holding.</p>
""",
        "body": """
<p>Das Werkzeug <strong>Fase</strong> liegt neben <em>Abrunden</em> und <em>Ohr</em> ([[ecken-abrunden]]).</p>
<h2>Bedienen</h2>
<p>Klicken Sie eine Ecke eines Linienzugs, Rechtecks oder Polygons an: Sie wird gerade abgeschnitten, entlang beider Kanten gleich weit. Eine neue Fase ist 3 mm lang.</p>
<h2>Später ändern</h2>
<p>An jeder angefasten Ecke steht ein Schild mit der Länge, zum Beispiel <code>F3</code>. <strong>Lange drücken</strong> öffnet es zum Eintippen – wie jedes Maßfeld mit [[formeln-in-feldern|Formeln]] und [[variablen|Variablen]]. Leeren Sie das Feld und drücken Sie <kbd>Enter</kbd>, ist die Ecke wieder spitz.</p>
<p>Der Eckpunkt selbst bleibt erhalten: Die Fase lässt sich jederzeit ändern oder wegnehmen, und [[abstand-bemassen|Abstände]] zur Ecke gelten weiter.</p>
""",
    },
    {
        "slug": "vervielfaeltigen", "cat": C, "title": "Vervielfältigen (Muster)",
        "title_en": "Pattern (array)",
        "lead": "Aus einer Form ein rechteckiges Muster aus verbundenen Kopien machen – die mit der Form lebt.",
        "lead_en": "Turn one shape into a rectangular pattern of linked copies that stays alive with the shape.",
        "neu": True,
        "body_en": """
<p>The <strong>Pattern</strong> tool (between Offset and the vector operations) turns the shape you click into a rectangular <strong>pattern</strong>. Unlike a plain copy, the pattern stays live: the copies (the “children”) hang on the source shape and follow it. Copies turned about a centre are made with the [[kreismuster|circular pattern]].</p>
<p>Choose the tool, click a shape and fill in the window:</p>
<table>
<tr><th>Field</th><th>Meaning</th></tr>
<tr><td>Axis 1 (X) · Quantity</td><td>How many shapes side by side (the source counted in).</td></tr>
<tr><td>Axis 1 (X) · Distance</td><td>Centre-to-centre distance across the width.</td></tr>
<tr><td>Axis 2 (Y) · Quantity</td><td>How many above one another.</td></tr>
<tr><td>Axis 2 (Y) · Distance</td><td>Centre-to-centre distance over the height.</td></tr>
</table>
{{img:vervielfaeltigen.png|The “Rectangular pattern” window with the preview “6 copies (3 × 2)”}}
<h2>What makes a pattern special</h2>
<ul>
<li>The source gets a small <strong>pattern marker</strong> (four dots). A <strong>double-click</strong> on it reopens the window for changes.</li>
<li>The children are drawn semi-transparent (60 %), as shadows of the source.</li>
<li>The children are firmly tied to the source: they can only be selected together, not one by one.</li>
<li><strong>Move</strong> the source and the whole pattern moves. <strong>Delete</strong> the source and the children go too.</li>
<li>A [[werkzeugwege-uebersicht|toolpath]] or any other tool always applies to the source and acts on every child. Children have no toolpaths of their own.</li>
</ul>
<h2>Dissolving a pattern</h2>
<p>With <em>Ungroup</em> (<kbd>⇧⌘G</kbd>) you dissolve the pattern: from then on each copy stands on its own, gets the source's toolpaths copied onto it and can be edited individually.</p>
<div class="neu-box"><p>Quantity and distances take numbers, [[variablen|variables]] and [[formeln-in-feldern|formulas]]. For example <code>platte_b / 50</code> columns fill the board whatever its width, and when a variable changes the pattern rebuilds – all in the spirit of [[parametrisch-uebersicht|parametric]] work. Every step can be [[rueckgaengig-wiederholen|undone]].</p></div>
""",
        "body": """
<p>Das Werkzeug <strong>Vervielfältigen</strong> (zwischen Versatz und den Vektoroperationen) macht aus der angeklickten Form ein rechteckiges <strong>Muster</strong>. Anders als beim bloßen Kopieren bleibt das Muster lebendig: Die Kopien (die „Kinder“) hängen an der Urform und folgen ihr. Kopien, die um einen Mittelpunkt gedreht sind, macht das [[kreismuster|Kreismuster]].</p>
<p>Wählen Sie das Werkzeug, klicken Sie eine Form an und tragen Sie im Fenster ein:</p>
<table>
<tr><th>Feld</th><th>Bedeutung</th></tr>
<tr><td>Achse 1 (X) · Anzahl</td><td>Wie viele Formen nebeneinander (die Urform mitgezählt).</td></tr>
<tr><td>Achse 1 (X) · Abstand</td><td>Abstand von Mitte zu Mitte in der Breite.</td></tr>
<tr><td>Achse 2 (Y) · Anzahl</td><td>Wie viele übereinander.</td></tr>
<tr><td>Achse 2 (Y) · Abstand</td><td>Abstand von Mitte zu Mitte in der Höhe.</td></tr>
</table>
{{img:vervielfaeltigen.png|Das Fenster „Rechteckiges Muster“ mit der Vorschau „6 Kopien (3 × 2)“}}
<h2>Was ein Muster besonders macht</h2>
<ul>
<li>Die Urform bekommt ein kleines <strong>Muster-Zeichen</strong> (vier Punkte). Ein <strong>Doppelklick</strong> darauf öffnet das Fenster wieder zum Ändern.</li>
<li>Die Kinder werden halb durchscheinend (60 %) gezeichnet, als Schatten der Urform.</li>
<li>Die Kinder sind fest mit der Urform verbunden: Sie lassen sich nur zusammen auswählen, nicht einzeln.</li>
<li><strong>Bewegen</strong> Sie die Urform, bewegt sich das ganze Muster. <strong>Löschen</strong> Sie die Urform, verschwinden auch die Kinder.</li>
<li>Ein [[werkzeugwege-uebersicht|Werkzeugweg]] oder ein anderes Werkzeug gilt immer der Urform und wirkt auf alle Kinder. Kinder haben keine eigenen Werkzeugwege.</li>
</ul>
<h2>Muster auflösen</h2>
<p>Mit <em>Gruppe auflösen</em> (<kbd>⇧⌘G</kbd>) lösen Sie das Muster: Ab dann steht jede Kopie für sich, bekommt die Werkzeugwege der Urform als eigene Kopie und lässt sich einzeln bearbeiten.</p>
<div class="neu-box"><p>Anzahl und Abstände nehmen Zahlen, [[variablen|Variablen]] und [[formeln-in-feldern|Formeln]]. So füllt zum Beispiel <code>platte_b / 50</code> Spalten die Platte, egal wie breit sie ist, und ändert sich eine Variable, baut sich das Muster neu – ganz im Sinne des [[parametrisch-uebersicht|parametrischen]] Arbeitens. Jeder Schritt lässt sich [[rueckgaengig-wiederholen|rückgängig]] machen.</p></div>
""",
    },
    {
        "slug": "kreismuster", "cat": C, "title": "Kreismuster",
        "title_en": "Circular pattern",
        "lead": "Ein Kreismuster dreht Kopien einer Form um einen Mittelpunkt – für Lochkreise, Speichen und Rosetten.",
        "lead_en": "A circular pattern turns copies of a shape about a centre – for bolt circles, spokes and rosettes.",
        "neu": True,
        "body_en": """
<p>The tool <strong>Circular pattern</strong> sits next to <em>Pattern</em> ([[vervielfaeltigen]]).</p>
<h2>Making one</h2>
<ol>
<li>Click the shape to be repeated.</li>
<li>Click the centre. It is taken from what you click:
<ul>
<li>the middle of another shape (a hole, a hub): the pattern follows that shape when it moves;</li>
<li>the crossing of a vertical and a horizontal [[hilfslinien|construction line]]: it follows the lines;</li>
<li>anywhere else: a free centre, marked by a ring with a cross that you can drag.</li>
</ul></li>
</ol>
<p>A new pattern has 6 pieces, spread evenly over 360°.</p>
<h2>Quantity and angle</h2>
<table>
<tr><th>Field</th><th>Meaning</th></tr>
<tr><td>Quantity</td><td>How many pieces, the shape itself included.</td></tr>
<tr><td>Angle (°)</td><td>The angle they are spread over. 360° spreads them evenly round the circle; a smaller angle puts the first and the last piece at its two ends.</td></tr>
</table>
<p>Both take numbers, [[variablen|variables]] and [[formeln-in-feldern|formulas]]. Double-click the pattern mark to change them again.</p>
<h2>What follows what</h2>
<ul>
<li>Move the <strong>shape</strong>, and every copy follows at the new radius.</li>
<li>Move the <strong>centre</strong>, and the whole pattern goes along; the radius stays.</li>
<li>As with the [[vervielfaeltigen|rectangular pattern]], toolpaths on the shape act on all copies.</li>
<li>Under <em>Properties</em>, <strong>Unlink pattern</strong> turns the copies into shapes of their own, each with the shape's toolpaths, and <strong>Delete</strong> removes the copies while the shape stays.</li>
</ul>
""",
        "body": """
<p>Das Werkzeug <strong>Kreismuster</strong> liegt neben <em>Vervielfältigen</em> ([[vervielfaeltigen]]).</p>
<h2>Anlegen</h2>
<ol>
<li>Klicken Sie die Form an, die sich wiederholen soll.</li>
<li>Klicken Sie den Mittelpunkt an. Er wird von dem genommen, worauf Sie klicken:
<ul>
<li>die Mitte einer anderen Form (ein Loch, eine Nabe): Das Muster folgt dieser Form, wenn sie sich bewegt;</li>
<li>die Kreuzung einer senkrechten und einer waagrechten [[hilfslinien|Hilfslinie]]: Es folgt den Linien;</li>
<li>irgendwo sonst: ein freier Mittelpunkt, markiert durch einen Ring mit Kreuz, den Sie ziehen können.</li>
</ul></li>
</ol>
<p>Ein neues Muster hat 6 Stück, gleichmäßig über 360° verteilt.</p>
<h2>Anzahl und Winkel</h2>
<table>
<tr><th>Feld</th><th>Bedeutung</th></tr>
<tr><td>Anzahl</td><td>Wie viele Stück, die Form selbst mitgezählt.</td></tr>
<tr><td>Winkel (°)</td><td>Über welchen Winkel sie verteilt werden. 360° verteilt sie gleichmäßig rundherum; ein kleinerer Winkel setzt das erste und das letzte Stück an seine beiden Enden.</td></tr>
</table>
<p>Beide nehmen Zahlen, [[variablen|Variablen]] und [[formeln-in-feldern|Formeln]]. Ein Doppelklick auf das Muster-Zeichen ändert sie wieder.</p>
<h2>Was wem folgt</h2>
<ul>
<li>Verschieben Sie die <strong>Form</strong>, folgen alle Kopien mit dem neuen Radius.</li>
<li>Verschieben Sie den <strong>Mittelpunkt</strong>, geht das ganze Muster mit; der Radius bleibt.</li>
<li>Wie beim [[vervielfaeltigen|rechteckigen Muster]] wirken Werkzeugwege auf der Form auf alle Kopien.</li>
<li>Unter <em>Eigenschaften</em> macht <strong>Muster entkoppeln</strong> die Kopien zu eigenen Formen, jede mit den Werkzeugwegen der Form, und <strong>Löschen</strong> entfernt die Kopien, die Form selbst bleibt.</li>
</ul>
""",
    },
    {
        "slug": "gruppieren", "cat": C, "title": "Gruppieren",
        "title_en": "Grouping",
        "lead": "Mehrere Formen zu einer Gruppe zusammenfassen, die sich wie eine Form auswählen lässt.",
        "lead_en": "Combine several shapes into a group that selects like a single shape.",
        "body_en": """
<p><strong>Group</strong> (<kbd>⌘G</kbd>) combines the selection: a click on any part then selects the whole group. Groups can themselves be grouped.</p>
<p><strong>Ungroup</strong>: choose the tool and click a group; its outermost level is dissolved, one level per click. <kbd>⇧⌘G</kbd> does the same for the selection. Copies of a group form their own new group ([[kopieren-einfuegen]]).</p>
""",
        "body": """
<p><strong>Gruppieren</strong> (<kbd>⌘G</kbd>) fasst die Auswahl zusammen: Ein Klick auf irgendein Teil wählt danach die ganze Gruppe. Gruppen lassen sich selbst wieder gruppieren.</p>
<p><strong>Gruppe auflösen</strong>: Werkzeug wählen und eine Gruppe anklicken; ihre äußerste Stufe wird aufgelöst, eine je Klick. <kbd>⇧⌘G</kbd> macht dasselbe mit der Auswahl. Kopien einer Gruppe bilden eine eigene, neue Gruppe ([[kopieren-einfuegen]]).</p>
""",
    },
    {
        "slug": "dxf-importieren", "cat": C, "title": "DXF und SVG importieren",
        "title_en": "Import DXF and SVG",
        "lead": "Zeichnungen aus anderen Programmen als DXF- oder SVG-Datei übernehmen.",
        "lead_en": "Bring in drawings from other programs as a DXF or SVG file.",
        "body_en": """
<p>The <strong>Import DXF</strong> tool reads a DXF file (R12, R14 and newer) and places its contents as <strong>one group</strong> in the drawing ([[gruppieren]]). It keeps its true size and comes into the middle of what you are looking at. Lines, arcs, circles and polylines become vectors you edit and give toolpaths like ones you drew yourself.</p>
<p>If the file names no unit, or holds more than one layer, a window asks first: which unit it was drawn in (mm or inch; a file set to imperial measure starts in inches), and which of its layers come in. All are ticked, each with how many shapes it holds and whether it was switched off or frozen in the drawing program. With <strong>Keep as CncCraft layers</strong> each layer of the file goes onto the layer of the same name ([[ebenenliste|layer list]]), made when there is none; otherwise everything goes onto the active layer.</p>
<p>The <strong>Import SVG</strong> tool next to it brings in an SVG file (from Inkscape, Illustrator, Affinity and the like) the same way: every path, rectangle, circle and polygon becomes a vector, curves stay exact curves. It comes into the middle of what you are looking at, made as big as fits the view well; after that its size can be typed under Properties. Text and pictures are left out and counted; turn text into paths in the drawing program first.</p>
<p>If the file changes later in the other program, <strong>Reload from disk</strong> in its properties reads it again, in the unit and with the layers chosen at the import.</p>
""",
        "body": """
<p>Das Werkzeug <strong>DXF importieren</strong> liest eine DXF-Datei (R12, R14 und neuer) und legt ihren Inhalt als <strong>eine Gruppe</strong> in die Zeichnung ([[gruppieren]]). Sie behält ihre echte Größe und kommt in die Mitte des Ausschnitts, den Sie gerade sehen. Linien, Bögen, Kreise und Polylinien werden zu Vektoren, die Sie wie selbst gezeichnete bearbeiten und mit Werkzeugwegen versehen.</p>
<p>Nennt die Datei keine Einheit oder hat sie mehr als eine Ebene, fragt vorher ein Fenster nach: in welcher Einheit sie gezeichnet wurde (mm oder Zoll; ist die Datei auf Zollmaße eingestellt, ist Zoll vorgewählt) und welche ihrer Ebenen kommen. Alle sind angehakt, jede mit der Zahl ihrer Formen und dem Hinweis, ob sie im Zeichenprogramm ausgeschaltet oder eingefroren war. Mit <strong>Als CncCraft-Ebenen übernehmen</strong> kommt jede Ebene der Datei auf die gleichnamige Ebene ([[ebenenliste|Ebenenliste]]), die angelegt wird, wenn es sie noch nicht gibt; sonst kommt alles auf die aktive Ebene.</p>
<p>Das Werkzeug <strong>SVG importieren</strong> daneben holt eine SVG-Datei (aus Inkscape, Illustrator, Affinity und Co.) genauso herein: Jeder Pfad, jedes Rechteck, jeder Kreis und jedes Polygon wird ein Vektor, Kurven bleiben exakte Kurven. Sie kommt in die Mitte des Ausschnitts, den Sie gerade sehen, und wird so groß, dass sie gut hineinpasst; danach lässt sich ihre Größe unter „Eigenschaften“ eintippen. Text und Bilder werden ausgelassen und gezählt; Text vorher im Zeichenprogramm in Pfade umwandeln.</p>
<p>Ändert sich die Datei später im anderen Programm, liest <strong>Neu von Platte laden</strong> unter „Eigenschaften“ sie noch einmal ein, in der Einheit und mit den Ebenen, die beim Import gewählt wurden.</p>
""",
    },
    {
        "slug": "bild-als-vorlage", "cat": C, "title": "Bild als Vorlage",
        "title_en": "Image as a template",
        "lead": "Ein Foto oder eine Skizze unter die Zeichnung legen, auf das richtige Maß bringen und nachzeichnen.",
        "lead_en": "Place a photo or sketch under the drawing, bring it to the right scale and trace it.",
        "neu": True,
        "body_en": """
<p><strong>Insert image</strong> loads an image (PNG, JPEG) onto an image layer ([[ebene-neu]]). It sits translucent under the drawing; set the opacity in the [[ebenenliste|layer list]].</p>
<h2>Calibrating</h2>
<p>To make the image to scale, click two points in the image with <strong>Calibrate image</strong> whose real distance you know (such as the ends of a ruler in the photo), and type the distance. CncCraft scales the image so it matches the board 1:1 – after that you can trace on it to exact size.</p>
""",
        "body": """
<p><strong>Bild einfügen</strong> lädt ein Bild (PNG, JPEG) auf eine Bild-Ebene ([[ebene-neu]]). Es liegt durchscheinend unter der Zeichnung; die Deckkraft stellen Sie in der [[ebenenliste]] ein.</p>
<h2>Kalibrieren</h2>
<p>Damit das Bild maßstäblich ist, klicken Sie mit <strong>Bild kalibrieren</strong> zwei Punkte im Bild an, deren echten Abstand Sie kennen (etwa die Enden eines mitfotografierten Lineals), und tippen den Abstand ein. CncCraft skaliert das Bild so, dass es 1:1 zur Platte passt – danach lässt sich darauf maßgenau nachzeichnen.</p>
""",
    },
]

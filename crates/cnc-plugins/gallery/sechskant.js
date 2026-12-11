// Hexagon by its width across flats
//
// A nut or a hex key is named by its width across flats (Schlüsselweite):
// the distance from one flat side to the opposite one. The corners lie on a
// circle that is wider: radius = width across flats / √3.

export default {
  name: "Sechskant",
  help: "Ein Sechskant nach Schlüsselweite, z. B. als Aufnahme für eine Mutter (M3 5,5 · M4 7 · M5 8 · M6 10 · M8 13 · M10 17 · M12 19 mm), auf Wunsch mit Bohrung.",

  params: {
    sw:   { label: "Schlüsselweite", type: "length", default: 13, min: 1, help: "von Fläche zu Fläche gemessen" },
    hole: { label: "Bohrung",        type: "length", default: 0,  min: 0, help: "0 ohne Loch, z. B. 8.4 für M8" },
  },

  icon(pen) {
    pen.solid(pen.polygon(6, 11));
    pen.hollow(pen.disc(0, 0, 4));
  },

  draw({ sw, hole }, cad) {
    const radius = sw / Math.sqrt(3);
    const corners = [];

    // With the first corner on the x axis, the top and bottom sides are flat.
    // (Turning it is up to the program, as for every shape.)
    for (let i = 0; i < 6; i++) {
      const radians = i * 60 * Math.PI / 180;
      corners.push([radius * Math.cos(radians), radius * Math.sin(radians)]);
    }
    cad.polygon("hexagon", corners);

    // The bolt hole only fits inside the flats.
    if (hole > 0 && hole < sw) {
      cad.circle("hole", 0, 0, hole / 2);
    }
  },
};

(function () {
  // A house spec from a seed: a plain object with every choice for one house (size, wall style, beams,
  // colors, roof, door, windows), so it can be tested without three.js and later saved in the game.
  // Walls: 'front' (+z gable wall, with no corner posts), 'back' (-z gable wall), 'left' (-x long wall) and
  // 'right' (+x long wall, both with corner posts). An opening x is across its wall, seen from outside.

  const WALL_DEPTH = 0.2;
  const MARGIN = 0.25;
  const GAP = 0.3;
  const WINDOW_TYPES = {
    small: { width: 0.45, height: 0.45, sill: 1.1 },
    standard: { width: 0.6, height: 0.7, sill: 0.95 },
    wide: { width: 0.9, height: 0.6, sill: 1.0 },
  };
  const PLASTERS = ['#d6c8a0', '#e0dccd', '#d8bf8a', '#d9b8a6', '#c9cdc4'];
  const FAMILIES = 8;
  const RIDGES = { planks: ['beam'], slate: ['half-round', 'angled', 'stone', 'none'], shingle: ['beam', 'none', 'angled'] };
  const RANGES = {
    width: [2.2, 3.2], depth: [2.2, 3.6], wallHeight: [2.2, 2.7], post: [0.18, 0.26], rough: [0, 0.015],
    pitch: [35, 55], sag: [0, 0.08], doorWidth: [0.7, 0.9], doorHeight: [1.2, 1.6],
  };

  // mulberry32: a small, fast seeded random number generator.
  function random(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  const round = (v) => Math.round(v * 100) / 100;

  // Half the free length of a wall between its corner posts (long walls) or between the long walls (gable walls).
  function wallSpan(spec, wall) {
    return wall === 'left' || wall === 'right' ? spec.depth / 2 - spec.post : spec.width / 2 - WALL_DEPTH;
  }
  // The width of the frame on each side of an opening: jamb posts for doors, trim for windows.
  function frame(spec, kind) {
    if (kind === 'door') return spec.post;
    return spec.style === 'timber' ? 0.12 : 0.09;
  }
  const outer = (spec, o) => o.width / 2 + frame(spec, o.kind);

  // A position on the wall for an opening, clear of the wall ends and of the openings already on it, or null.
  function place(rng, spec, wall, o, taken) {
    const span = wallSpan(spec, wall) - MARGIN - outer(spec, o);
    if (span < 0) return null;
    for (let i = 0; i < 24; i++) {
      const x = (2 * rng() - 1) * span;
      if (taken.every((t) => Math.abs(t.x - x) >= outer(spec, t) + outer(spec, o) + GAP)) return round(x);
    }
    return null;
  }

  function generate(seed) {
    const rng = random(seed * 9973 + 17);
    const between = ([a, b]) => a + (b - a) * rng();
    const pick = (list) => list[Math.floor(rng() * list.length)];
    const cube = between([2.3, 2.9]);
    const spec = {
      seed,
      width: round(Math.min(RANGES.width[1], Math.max(RANGES.width[0], cube + (rng() - 0.5) * 0.6))),
      depth: round(Math.min(RANGES.depth[1], Math.max(RANGES.depth[0], cube + (rng() - 0.3) * 1.0))),
      wallHeight: round(between(RANGES.wallHeight)),
      style: pick(['timber', 'timber', 'board', 'vertical']),
      post: round(between(RANGES.post)),
      rough: rng() < 0.5 ? 0 : Math.round(between([0.006, RANGES.rough[1]]) * 1000) / 1000,
      braces: pick(['none', 'up', 'up', 'down']),
      railY: pick([0.55, 1.0]),
      plaster: pick(PLASTERS),
      family: Math.floor(rng() * FAMILIES),
    };
    const covering = pick(['planks', 'slate', 'slate', 'shingle', 'shingle']);
    spec.roof = { covering, pitch: Math.round(between(RANGES.pitch)), sag: round(between(RANGES.sag)), ridge: pick(RIDGES[covering]) };
    const doorWall = rng() < 0.6 ? 'front' : pick(['left', 'right']);
    const door = { kind: 'door', wall: doorWall, width: round(between(RANGES.doorWidth)), height: round(between(RANGES.doorHeight)), hinges: spec.style === 'vertical' };
    const openings = [];
    door.x = place(rng, spec, doorWall, door, []) ?? 0;
    openings.push(door);
    const counts = { front: Math.floor(rng() * 2), back: Math.floor(rng() * 2), left: Math.floor(rng() * 3), right: Math.floor(rng() * 3) };
    for (const wall of ['front', 'back', 'left', 'right']) {
      for (let i = 0; i < counts[wall]; i++) {
        const type = pick(Object.keys(WINDOW_TYPES));
        const win = { kind: 'window', wall, type, ...WINDOW_TYPES[type] };
        const x = place(rng, spec, wall, win, openings.filter((o) => o.wall === wall));
        if (x !== null) openings.push({ ...win, x });
      }
    }
    spec.openings = openings;
    return spec;
  }

  globalThis.HOUSEGEN = { generate, wallSpan, frame, WINDOW_TYPES, PLASTERS, RIDGES, RANGES, MARGIN, GAP, WALL_DEPTH };
})();

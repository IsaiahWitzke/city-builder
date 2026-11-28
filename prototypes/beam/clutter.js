(function () {
  // Crates and barrels for the ground around buildings, as plain records in meters (no three.js), so
  // node check.js can test them. y is up. A pile has its back at z = 0 and stands toward +z, so a pile
  // against a wall has its local +z along the outward wall normal.

  const BOARD = 0.12;
  const BATTEN = { width: 0.055, depth: 0.022 };
  const PANEL = 0.02;
  const CRATES = { big: [0.6, 0.55, 0.6], small: [0.45, 0.42, 0.45], long: [0.8, 0.45, 0.5] };
  const BARREL = { height: 0.8, end: 0.24, belly: 0.29, staves: 14, stave: 0.03, headInset: 0.02, headThick: 0.03 };
  const HOOP = { height: 0.045, thick: 0.008 };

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

  const axis = (k, s = 1) => [0, 1, 2].map((i) => (i === k ? s : 0));
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const add = (...vs) => [0, 1, 2].map((i) => vs.reduce((s, v) => s + v[i], 0));
  const scale = (v, k) => v.map((x) => x * k);

  // The 6 slabs of a closed box, W × H × D outside and t thick, with no overlap: the top and bottom cover
  // the whole box, the front and back (±z) fit between them, and the sides (±x) fit between all 4.
  // n: the normal axis, s: its sign, u: the axis along the slab, offset: the slab center along n.
  function shell(W, H, D, t) {
    const dims = [W, H, D];
    return [[1, 0, W, D], [2, 0, W, H - 2 * t], [0, 2, D - 2 * t, H - 2 * t]].flatMap(([n, u, uSize, vSize]) =>
      [1, -1].map((s) => ({ n, s, u, v: 3 - n - u, uSize, vSize, offset: s * (dims[n] / 2 - t / 2) })));
  }

  // A box on a face: centered at (cu, cv) in the face, its length at `angle` from u toward v, its
  // thickness along the face normal with its center at `at` on the normal axis. The box axes: x across,
  // y out of the face, z along the length; size is [x, y, z].
  function onFace(f, cu, cv, angle, width, length, thick, at) {
    const y = axis(f.n, f.s);
    const z = add(scale(axis(f.u), Math.cos(angle)), scale(axis(f.v), Math.sin(angle)));
    return { center: add(scale(axis(f.u), cu), scale(axis(f.v), cv), axis(f.n, at)), x: cross(y, z), y, z, size: [width, thick, length] };
  }

  // A crate, centered at the origin: 6 board panels (the boards run along u, `board` wide), a frame of 4
  // battens on each face, and a diagonal brace on each side face. The panels are smaller by the batten
  // depth, so the battens lie on them. The brace is thinner than the battens, so its ends go into the frame
  // and no faces of the 2 lie in one plane. flip turns the braces the other way.
  function crateParts({ size, flip = false }) {
    const [w, h, d] = size;
    const t = BATTEN.depth;
    const parts = shell(w - 2 * t, h - 2 * t, d - 2 * t, PANEL).map((f) => ({
      kind: 'panel', board: f.vSize / Math.max(1, Math.round(f.vSize / BOARD)), ...onFace(f, 0, 0, 0, f.vSize, f.uSize, PANEL, f.offset),
    }));
    const bw = BATTEN.width;
    for (const f of shell(w, h, d, t)) {
      const [hu, hv] = [f.uSize / 2, f.vSize / 2];
      for (const s of [1, -1]) {
        parts.push({ kind: 'batten', ...onFace(f, 0, s * (hv - bw / 2), 0, bw, f.uSize, t, f.offset) });
        parts.push({ kind: 'batten', ...onFace(f, s * (hu - bw / 2), 0, Math.PI / 2, bw, f.vSize - 2 * bw, t, f.offset) });
      }
      if (f.n === 1) continue;
      const [du, dv] = [2 * (hu - bw), 2 * (hv - bw)];
      const angle = Math.atan2((flip ? -1 : 1) * dv, du);
      parts.push({ kind: 'brace', ...onFace(f, 0, 0, angle, bw, Math.hypot(du, dv) + bw, 0.8 * t, f.offset - f.s * 0.1 * t) });
    }
    return parts;
  }

  // The barrel radius at height y from its middle: `end` at the ends and `belly` in the middle.
  function barrelRadius(y) {
    const u = (2 * y) / BARREL.height;
    return BARREL.end + (BARREL.belly - BARREL.end) * (1 - u * u);
  }

  // The iron hoops of a barrel (heights from its middle): one near each end, just under the head, and one
  // at each quarter. r0 and r1 are the outer radii at y0 and y1, `thick` out from the staves.
  function barrelHoops() {
    const { height, thick } = HOOP;
    const top = BARREL.height / 2 - BARREL.headInset - BARREL.headThick - height / 2;
    return [-top, -0.22 * BARREL.height, 0.22 * BARREL.height, top].map((c) => {
      const [y0, y1] = [c - height / 2, c + height / 2];
      return { y0, y1, r0: barrelRadius(y0) + BARREL.stave / 2 + thick, r1: barrelRadius(y1) + BARREL.stave / 2 + thick };
    });
  }

  // The ground rectangle [x0, z0, x1, z1] of an item in pile space.
  function footprint(item) {
    const [x, , z] = item.pos;
    const [c, s] = [Math.abs(Math.cos(item.turn)), Math.abs(Math.sin(item.turn))];
    const [hw, hd] = item.type === 'crate' ? [item.size[0] / 2, item.size[2] / 2] : item.lying ? [BARREL.height / 2, BARREL.belly] : [BARREL.belly, BARREL.belly];
    const [ex, ez] = item.type === 'barrel' && !item.lying ? [hw, hd] : [c * hw + s * hd, s * hw + c * hd];
    return [x - ex, z - ez, x + ex, z + ez];
  }

  function extent(items) {
    const fs = items.map(footprint);
    return [0, 1, 2, 3].map((k) => (k < 2 ? Math.min(...fs.map((f) => f[k])) : Math.max(...fs.map((f) => f[k]))));
  }

  // Items: crates stand with their bottom at pos (y is the top of what they stand on); a lying barrel
  // has pos on the ground under its axis, which runs along its local x. The seed stays under 1000: the wood
  // shader adds seed × 3.73 m to the position, and at millions of meters a 32-bit float is too coarse for the grain.
  function itemMaker(rng) {
    const jitter = (a) => (rng() - 0.5) * a;
    const seed = () => Math.floor(rng() * 1000);
    return {
      crate: (type, x, z, y = 0) => ({
        type: 'crate', size: CRATES[type], flip: rng() < 0.5,
        pos: [x + jitter(0.03), y, z + jitter(0.03)], turn: jitter(y > 0 ? 0.4 : 0.12), seed: seed(),
      }),
      barrel: (x, z, y = 0, lying = false) => ({
        type: 'barrel', lying,
        pos: [x + jitter(0.02), y, z + jitter(0.02)], turn: lying ? jitter(0.2) : rng() * 2 * Math.PI, seed: seed(),
      }),
    };
  }

  const BIG_H = CRATES.big[1];
  const PILES = {
    crate: ({ crate }) => [crate('big', 0, 0)],
    'crate pair': ({ crate }) => [crate('big', -0.34, 0), crate('small', 0.33, 0)],
    'crate stack': ({ crate }) => [crate('big', 0, 0), crate('small', 0, 0, BIG_H)],
    'crate pyramid': ({ crate }) => [crate('big', -0.33, 0), crate('big', 0.33, 0), crate('small', 0, 0, BIG_H)],
    'long crate': ({ crate }) => [crate('long', 0, 0), crate('small', 0.1, 0, CRATES.long[1])],
    barrel: ({ barrel }) => [barrel(0, 0)],
    'barrel pair': ({ barrel }) => [barrel(-0.31, 0), barrel(0.31, 0)],
    'barrel trio': ({ barrel }) => [barrel(-0.31, 0), barrel(0.31, 0), barrel(0, 0.54)],
    'barrel on its side': ({ barrel }) => [barrel(0, 0, 0, true)],
    'crate and barrel': ({ crate, barrel }) => [crate('big', -0.34, 0), barrel(0.33, 0)],
    'barrel on a crate': ({ crate, barrel }) => [crate('big', 0, 0), barrel(0, 0, BIG_H)],
  };

  // The items of a pile, moved along z so the back of the pile is at z = 0.
  function pile(kind, rng) {
    const items = PILES[kind](itemMaker(rng));
    const back = extent(items)[1];
    for (const item of items) item.pos[2] -= back;
    return items;
  }

  // The ground rectangle of a pile at `at` (x, z) turned by `turn` about y, in the space of `at`.
  function placedBox(ext, at, turn) {
    const [c, s] = [Math.cos(turn), Math.sin(turn)];
    const xs = [];
    const zs = [];
    for (const x of [ext[0], ext[2]]) {
      for (const z of [ext[1], ext[3]]) {
        xs.push(at[0] + c * x + s * z);
        zs.push(at[1] - s * x + c * z);
      }
    }
    return [Math.min(...xs), Math.min(...zs), Math.max(...xs), Math.max(...zs)];
  }
  const overlaps = (a, b, room = 0) => a[0] < b[2] + room && b[0] < a[2] + room && a[1] < b[3] + room && b[1] < a[3] + room;

  // Piles around a house of width (x) × depth (z) at the origin, with its door on the front (+z) wall
  // from door[0] to door[1]: first `wallPiles` against the walls (`gap` out), then `freePiles` on open
  // ground up to `reach` from the walls, at least 0.7 m from them. Each pile kind comes once, in a random
  // order from the seed; a kind that does not fit against a wall goes to the open ground. The door and the
  // ground in front of it stay clear. Each pile: { kind, items, at: [x, z], turn, box }.
  function aroundHouse({ width, depth, door = null }, seed, { wallPiles = 6, freePiles = 5, gap = 0.04, reach = 2.6 } = {}) {
    const rng = random(seed * 7919 + 3);
    const kinds = Object.keys(PILES);
    for (let i = kinds.length - 1; i > 0; i--) {
      const j = Math.floor(rng() * (i + 1));
      [kinds[i], kinds[j]] = [kinds[j], kinds[i]];
    }
    const house = [-width / 2, -depth / 2, width / 2, depth / 2];
    const doorZone = door && [door[0] - 0.3, depth / 2, door[1] + 0.3, depth / 2 + reach + 1];
    const placed = [];
    const free = (box, room) => placed.every((p) => !overlaps(p.box, box, room));
    const walls = [[0, 1], [0, -1], [1, 0], [-1, 0]].map(([nx, nz]) => ({ nx, nz, length: nx ? depth : width, dist: nx ? width / 2 : depth / 2 }));
    const later = [];
    for (const kind of kinds) {
      if (placed.length >= wallPiles) {
        later.push(kind);
        continue;
      }
      const items = pile(kind, rng);
      const ext = extent(items);
      const half = Math.max(-ext[0], ext[2]);
      let done = false;
      for (let attempt = 0; attempt < 30 && !done; attempt++) {
        const wall = walls[Math.floor(rng() * walls.length)];
        const room = wall.length / 2 - half + 0.15;
        if (room < 0) continue;
        const along = (2 * rng() - 1) * room;
        const turn = Math.atan2(wall.nx, wall.nz);
        const at = [wall.nx * (wall.dist + gap) + Math.cos(turn) * along, wall.nz * (wall.dist + gap) - Math.sin(turn) * along];
        const box = placedBox(ext, at, turn);
        if (doorZone && overlaps(box, doorZone) || !free(box, 0.15)) continue;
        placed.push({ kind, items, at, turn, box });
        done = true;
      }
      if (!done) later.push(kind);
    }
    for (const kind of later.slice(0, freePiles)) {
      const items = pile(kind, rng);
      const ext = extent(items);
      for (let attempt = 0; attempt < 60; attempt++) {
        const at = [(2 * rng() - 1) * (width / 2 + reach), (2 * rng() - 1) * (depth / 2 + reach)];
        const turn = Math.floor(rng() * 4) * (Math.PI / 2) + (rng() - 0.5) * 0.5;
        const box = placedBox(ext, at, turn);
        if (overlaps(box, house, 0.7) || (doorZone && overlaps(box, doorZone)) || !free(box, 0.3)) continue;
        placed.push({ kind, items, at, turn, box });
        break;
      }
    }
    return placed;
  }

  // The distance from the segment a–b to the box [x0, z0, x1, z1] (0 where they cross).
  function segmentBoxDistance(a, b, box) {
    const inside = (p) => p[0] >= box[0] && p[0] <= box[2] && p[1] >= box[1] && p[1] <= box[3];
    if (inside(a) || inside(b)) return 0;
    let [t0, t1] = [0, 1];
    const d = [b[0] - a[0], b[1] - a[1]];
    const clip = (p, q) => {
      if (Math.abs(p) < 1e-12) return q >= 0;
      const r = q / p;
      if (p < 0) t0 = Math.max(t0, r);
      else t1 = Math.min(t1, r);
      return t0 <= t1;
    };
    if (clip(-d[0], a[0] - box[0]) && clip(d[0], box[2] - a[0]) && clip(-d[1], a[1] - box[1]) && clip(d[1], box[3] - a[1])) return 0;
    const toBox = (p) => Math.hypot(Math.max(box[0] - p[0], 0, p[0] - box[2]), Math.max(box[1] - p[1], 0, p[1] - box[3]));
    const toSegment = (p) => {
      const l2 = d[0] * d[0] + d[1] * d[1];
      const t = l2 > 0 ? Math.max(0, Math.min(1, ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2)) : 0;
      return Math.hypot(p[0] - a[0] - d[0] * t, p[1] - a[1] - d[1] * t);
    };
    return Math.min(toBox(a), toBox(b), ...[[box[0], box[1]], [box[2], box[1]], [box[0], box[3]], [box[2], box[3]]].map(toSegment));
  }

  // The ground in front of a door ({ at, n, width } in meters, at on the wall line): 30 cm on each side, 1.8 m out.
  const doorZone = (door) => placedBox([-door.width / 2 - 0.3, -0.2, door.width / 2 + 0.3, 1.8], door.at, Math.atan2(door.n[0], door.n[1]));

  // Piles for a town, in meters. walls: { a, b, n, gap } wall lines that face open ground (n outward; a pile stands
  // `gap` out, at least `end` from a and b). spots: { at, r } open ground, where the middle of a free pile may be.
  // doors: { at, n, width }; the ground in front of each stays clear. segments: { a, b, r } that no pile may come
  // within r of (all wall lines, paths). boxes: [x0, z0, x1, z1] that no pile may overlap (fields, hay bales).
  // The kinds come in a random order from the seed, each kind once before any comes again. A pile that does not fit
  // after some tries is left out.
  function scatter({ walls, spots, doors = [], segments = [], boxes = [] }, seed, { wallPiles, freePiles, end = 0.35 }) {
    const rng = random(seed * 7919 + 11);
    let queue = [];
    const nextKind = () => {
      if (!queue.length) {
        queue = Object.keys(PILES);
        for (let i = queue.length - 1; i > 0; i--) {
          const j = Math.floor(rng() * (i + 1));
          [queue[i], queue[j]] = [queue[j], queue[i]];
        }
      }
      return queue.shift();
    };
    const zones = doors.map(doorZone);
    const placed = [];
    const fits = (box, room) => !zones.some((z) => overlaps(box, z)) && !boxes.some((b) => overlaps(box, b))
      && segments.every((s) => segmentBoxDistance(s.a, s.b, box) > s.r) && placed.every((p) => !overlaps(p.box, box, room));
    const place = (count, tries, attempt) => {
      for (let i = 0; i < count; i++) {
        const kind = nextKind();
        const items = pile(kind, rng);
        const ext = extent(items);
        for (let k = 0; k < tries; k++) {
          const spot = attempt(ext);
          if (!spot) continue;
          const box = placedBox(ext, spot.at, spot.turn);
          if (!fits(box, spot.room)) continue;
          placed.push({ kind, items, at: spot.at, turn: spot.turn, box });
          break;
        }
      }
    };
    if (walls.length) {
      place(wallPiles, 30, (ext) => {
        const w = walls[Math.floor(rng() * walls.length)];
        const L = Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]);
        const room = L / 2 - Math.max(-ext[0], ext[2]) - end;
        if (room < 0) return null;
        const along = (2 * rng() - 1) * room;
        const t = [(w.b[0] - w.a[0]) / L, (w.b[1] - w.a[1]) / L];
        const m = [(w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2];
        return { at: [m[0] + t[0] * along + w.n[0] * w.gap, m[1] + t[1] * along + w.n[1] * w.gap], turn: Math.atan2(w.n[0], w.n[1]), room: 0.15 };
      });
    }
    if (spots.length) {
      place(freePiles, 40, () => {
        const s = spots[Math.floor(rng() * spots.length)];
        const [a, r] = [rng() * 2 * Math.PI, s.r * Math.sqrt(rng())];
        return { at: [s.at[0] + r * Math.cos(a), s.at[1] + r * Math.sin(a)], turn: Math.floor(rng() * 4) * (Math.PI / 2) + (rng() - 0.5) * 0.5, room: 0.3 };
      });
    }
    return placed;
  }

  globalThis.CLUTTER = { BOARD, BATTEN, PANEL, CRATES, BARREL, HOOP, PILES, random, shell, crateParts, barrelRadius, barrelHoops, footprint, extent, pile, placedBox, overlaps, aroundHouse, segmentBoxDistance, doorZone, scatter };
})();

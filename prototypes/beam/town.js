(function () {
  // Buildings on the grid of grid.js, as in prototypes/grid-irregular (roofs.rs, cases.rs, scenes.rs), but the
  // output is plain records in grid units, not meshes. Roof heights are in levels (steps of the roof rise of
  // the building): 0 at the eave, 1 at the points of a row (and on a row ridge), 2 on a strip ridge.
  const G = globalThis.GRID;
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
  const len = (v) => Math.hypot(v[0], v[1]);
  const unit = (v) => [v[0] / len(v), v[1] / len(v)];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
  const midId = (a, b) => `m${G.edgeKey(a, b)}`;

  // The kind is the low 4 bits of a key (the family is the rest): 0 to 4 are houses, 5 a path, 6 a barn, 7 a wheat
  // field, 8 a pine tree, 9 a blocky tree, 10 a lumber camp.
  const PATH = 5;
  const BARN = 6;
  const FIELD = 7;
  const PINE = 8;
  const BLOCKY = 9;
  const LUMBER = 10;
  const kindOf = (key) => key & 15;
  const isField = (key) => key !== null && kindOf(key) === FIELD;
  const isPath = (key) => key !== null && kindOf(key) === PATH;
  const isTree = (key) => key !== null && (kindOf(key) === PINE || kindOf(key) === BLOCKY);
  const isCamp = (key) => key !== null && kindOf(key) === LUMBER;
  // The board as the buildings see it: field, path, tree, and lumber camp points are empty (a camp is an open shed,
  // with no walls of the town kit).
  const solid = (board) => ({ grid: board.grid, key: (p) => { const k = board.key(p); return isField(k) || isPath(k) || isTree(k) || isCamp(k) ? null : k; } });

  function classify(g, members) {
    const terrace = { model: 'terrace', sides: new Map() };
    const set = new Set(members);
    const full = [...new Set(members.flatMap((p) => g.cellsOf[p]))].filter((c) => g.cells[c].every((p) => set.has(p))).sort((a, b) => a - b);
    if (!full.length) return { model: 'rows', sides: new Map() };
    const isFull = new Set(full);
    const fullAcross = (f, k) => {
      const c = g.cells[f];
      const o = G.across(g, f, c[k], c[(k + 1) % 4]);
      return o !== null && isFull.has(o) ? o : null;
    };
    const axis = new Map();
    for (const f of full) {
      const c = g.cells[f];
      const shared = [0, 1, 2, 3].filter((k) => fullAcross(f, k) !== null);
      let a;
      if (!shared.length) {
        const l = (k) => len(sub(g.points[c[k]], g.points[c[(k + 1) % 4]]));
        a = l(0) + l(2) <= l(1) + l(3) ? 0 : 1;
      } else if (shared.length === 1) a = shared[0] % 2;
      else if (shared.length === 2 && shared[0] + 2 === shared[1]) a = shared[0] % 2;
      else return terrace;
      axis.set(f, a);
    }
    const sides = new Map();
    const queue = [full[0]];
    const done = new Set([full[0]]);
    while (queue.length) {
      const f = queue.shift();
      const c = g.cells[f];
      const a = axis.get(f);
      const one = [c[(a + 1) % 4], c[(a + 2) % 4]];
      const zero = [c[(a + 3) % 4], c[a]];
      const fromOne = one.map((p) => sides.get(p)).find((v) => v !== undefined);
      const fromZero = zero.map((p) => sides.get(p)).find((v) => v !== undefined);
      const label = fromOne ?? (fromZero === undefined ? 1 : 1 - fromZero);
      for (const [points, value] of [[one, label], [zero, 1 - label]]) {
        for (const p of points) {
          if (!sides.has(p)) sides.set(p, value);
          else if (sides.get(p) !== value) return terrace;
        }
      }
      for (const k of [a, (a + 2) % 4]) {
        const o = fullAcross(f, k);
        if (o !== null && !done.has(o)) {
          done.add(o);
          queue.push(o);
        }
      }
    }
    if (done.size !== full.length || members.some((p) => !sides.has(p))) return terrace;
    return { model: 'strip', sides };
  }

  // Each building (connected points with the same key), its roof model, and for strips the side of the ridge
  // that each point is on.
  function plan(board) {
    board = solid(board);
    const g = board.grid;
    const n = g.points.length;
    const building = new Array(n).fill(-1);
    const model = new Array(n).fill('rows');
    const side = new Array(n).fill(0);
    const buildings = [];
    for (let start = 0; start < n; start++) {
      const key = board.key(start);
      if (key === null || building[start] >= 0) continue;
      const id = buildings.length;
      const members = [start];
      building[start] = id;
      for (let i = 0; i < members.length; i++) {
        for (const q of g.neighbors[members[i]]) {
          if (building[q] < 0 && board.key(q) === key) {
            building[q] = id;
            members.push(q);
          }
        }
      }
      const c = classify(g, members);
      for (const p of members) {
        model[p] = c.model;
        side[p] = c.sides.get(p) ?? 0;
      }
      buildings.push({ id, key, points: members, model: c.model, first: Math.min(...members) });
    }
    return { building, model, side, buildings };
  }

  // Row rules: true when a ridge runs from p along the grid line to its neighbor `toward`.
  function ridge(board, p, toward, key) {
    const g = board.grid;
    if (board.key(toward) === key) return true;
    const joined = g.neighbors[p].filter((q) => board.key(q) === key);
    if (!joined.length) return !!g.line[p] && g.line[p].includes(toward);
    if (joined.length === 1) return G.opposite(g, p, joined[0]) === toward;
    return false;
  }

  function rowQuarter(board, p, u, v, opposite, key) {
    const same = (q) => board.key(q) === key;
    const onU = ridge(board, p, u, key);
    const onV = ridge(board, p, v, key);
    if (onU && onV) return [same(opposite) ? 'flat' : 'valley', false];
    if (onU) return [same(u) ? 'slope' : 'gable', false];
    if (onV) return [same(v) ? 'slope' : 'gable', true];
    return ['hip', false];
  }

  function rowLevels(slot, onV) {
    const l = { slope: [1, 1, 0, 0], gable: [1, 1, 0, 0], hip: [1, 0, 0, 0], valley: [1, 1, 0, 1] }[slot] ?? [1, 1, 1, 1];
    return onV ? [l[0], l[3], l[2], l[1]] : l;
  }

  function stripLevel(board, P, p, q, key) {
    const g = board.grid;
    if (board.key(q) === key) return P.side[p] !== P.side[q] ? 2 : 1;
    const along = g.neighbors[p].filter((r) => board.key(r) === key && P.side[r] === P.side[p]);
    return along.length === 1 && G.opposite(g, p, along[0]) === q ? 1 : 0;
  }

  function stripCenter(board, P, corners, key) {
    const ridged = [0, 1, 2, 3].some((k) => {
      const [a, b] = [corners[k], corners[(k + 1) % 4]];
      return board.key(a) === key && board.key(b) === key && P.side[a] !== P.side[b];
    });
    return ridged ? 2 : 0;
  }

  // The roof over the quarter of filled corner k: heights in levels at the corner, the middle of the edge to
  // the next corner (u), the cell center, and the middle of the edge to the previous corner (v).
  function quarterOf(board, P, corners, k, key) {
    const [p, u, opposite, v] = [0, 1, 2, 3].map((i) => corners[(k + i) % 4]);
    const model = P.model[p];
    if (model === 'rows') {
      const [slot, onV] = rowQuarter(board, p, u, v, opposite, key);
      return { slot, heights: rowLevels(slot, onV), model };
    }
    if (model === 'strip') {
      return { slot: 'strip', heights: [1, stripLevel(board, P, p, u, key), stripCenter(board, P, corners, key), stripLevel(board, P, p, v, key)], model };
    }
    return { slot: 'terrace', heights: [0, 0, 0, 0], model };
  }

  // All records of a board: wall halves, party-wall halves, roof quarters, faces, joints, and ridge segments.
  // A wall half runs from the middle of a cell edge (a) to the cell center (b); its outward normal points
  // to the empty corner.
  function build(board) {
    board = solid(board);
    const g = board.grid;
    const P = plan(board);
    const walls = [];
    const parties = [];
    const quarters = [];
    g.cells.forEach((corners, c) => {
      const keys = corners.map((p) => board.key(p));
      const pts = corners.map((p) => g.points[p]);
      const center = [pts.reduce((s, q) => s + q[0], 0) / 4, pts.reduce((s, q) => s + q[1], 0) / 4];
      const qs = keys.map((key, k) => (key === null ? null : quarterOf(board, P, corners, k, key)));
      for (let k = 0; k < 4; k++) {
        const next = (k + 1) % 4;
        const at = mid(pts[k], pts[next]);
        const aId = midId(corners[k], corners[next]);
        const base = { cell: c, edge: k, a: at, b: center, aId, bId: `c${c}` };
        const wall = (filled, empty, levels, model) => {
          const d = sub(center, at);
          let n = unit([-d[1], d[0]]);
          if (dot(n, sub(g.points[empty], at)) < 0) n = [-n[0], -n[1]];
          walls.push({ ...base, owner: P.building[filled], filled, empty, levels, n, length: len(d), terrace: model === 'terrace' });
        };
        if (keys[k] !== null && keys[next] === null) wall(corners[k], corners[next], [qs[k].heights[1], qs[k].heights[2]], qs[k].model);
        else if (keys[k] === null && keys[next] !== null) wall(corners[next], corners[k], [qs[next].heights[3], qs[next].heights[2]], qs[next].model);
        else if (keys[k] !== null && keys[k] !== keys[next]) {
          parties.push({ ...base, owners: [P.building[corners[k]], P.building[corners[next]]], levels: [[qs[k].heights[1], qs[k].heights[2]], [qs[next].heights[3], qs[next].heights[2]]], terrace: [qs[k].model === 'terrace', qs[next].model === 'terrace'] });
        }
      }
      qs.forEach((q, k) => {
        if (!q) return;
        const prev = (k + 3) % 4;
        const open = q.model !== 'terrace' ? [keys[(k + 1) % 4] === null, keys[prev] === null] : [false, false];
        quarters.push({
          ...q, cell: c, k, owner: P.building[corners[k]], corners: pts, open,
          points: [pts[k], mid(pts[k], pts[(k + 1) % 4]), center, mid(pts[k], pts[prev])],
          ids: [`p${corners[k]}`, midId(corners[k], corners[(k + 1) % 4]), `c${c}`, midId(corners[k], corners[prev])],
        });
      });
    });
    // A ridge end is open (a gable end) where the ridge meets an outside wall of its building.
    const wallEnds = new Set(walls.flatMap((w) => [`${w.owner}|${w.aId}`, `${w.owner}|${w.bId}`]));
    const ridgeList = ridges(P, quarters).map((r) => ({ ...r, open: r.ids.map((id) => wallEnds.has(`${r.owner}|${id}`)) }));
    return { grid: g, plan: P, walls, parties, quarters, faces: faces(walls), joints: joints(walls), ridges: ridgeList };
  }

  // Wheat fields: connected field points with the same key.
  function fields(board) {
    const g = board.grid;
    const seen = new Set();
    const out = [];
    g.points.forEach((_, start) => {
      const key = board.key(start);
      if (!isField(key) || seen.has(start)) return;
      const points = [start];
      seen.add(start);
      for (let i = 0; i < points.length; i++) {
        for (const q of g.neighbors[points[i]]) {
          if (!seen.has(q) && board.key(q) === key) {
            seen.add(q);
            points.push(q);
          }
        }
      }
      out.push({ key, points, first: Math.min(...points) });
    });
    return out;
  }

  // Paths: the path points (of any family, they all join) and the grid edges between 2 path points.
  function paths(board) {
    const g = board.grid;
    const points = g.points.map((_, p) => p).filter((p) => isPath(board.key(p)));
    const edges = points.flatMap((p) => g.neighbors[p].filter((q) => q > p && isPath(board.key(q))).map((q) => [p, q]));
    return { points, edges };
  }

  // People: spots on open ground, in grid units, at most `reach` from a building or path point (so in the town), at
  // least `clear` outside the square of half a unit around every point with a building, field, or tree, and `gap`
  // apart. Each spot has a turn and a family (0 to families - 1). Fewer come when there is no room.
  function people(board, { count, seed, clear, gap, reach = 2, families = 8 }) {
    const g = board.grid;
    const blocked = g.points.filter((_, p) => board.key(p) !== null && !isPath(board.key(p)));
    const anchors = g.points.filter((_, p) => {
      const k = board.key(p);
      return k !== null && !isField(k) && !isTree(k);
    });
    if (!anchors.length) return [];
    const [xs, zs] = [g.points.map((q) => q[0]), g.points.map((q) => q[1])];
    const [x0, x1, z0, z1] = [Math.min(...xs), Math.max(...xs), Math.min(...zs), Math.max(...zs)];
    const out = [];
    for (let i = 0; out.length < count && i < count * 300; i++) {
      const at = [x0 + hash(seed, i, 1) * (x1 - x0), z0 + hash(seed, i, 2) * (z1 - z0)];
      const far = (q) => Math.max(Math.abs(q[0] - at[0]), Math.abs(q[1] - at[1]));
      if (blocked.some((q) => far(q) < 0.5 + clear) || !anchors.some((q) => far(q) <= reach)) continue;
      if (out.some((o) => Math.hypot(o.at[0] - at[0], o.at[1] - at[1]) < gap)) continue;
      out.push({ at, turn: hash(seed, i, 3) * 2 * Math.PI, family: Math.floor(hash(seed, i, 4) * families) });
    }
    return out;
  }

  // Trees: each tree point and its kind (PINE or BLOCKY).
  function trees(board) {
    return board.grid.points.map((_, p) => p).filter((p) => isTree(board.key(p))).map((p) => ({ p, kind: kindOf(board.key(p)) }));
  }

  // Lumber camps: each lumber camp point.
  function camps(board) {
    return board.grid.points.map((_, p) => p).filter((p) => isCamp(board.key(p)));
  }

  // An outside face: the 2 wall halves of a building across one grid edge from a filled point to an empty one.
  function faces(walls) {
    const map = new Map();
    for (const w of walls) {
      const key = `${w.owner}|${w.aId}`;
      if (!map.has(key)) map.set(key, { owner: w.owner, id: w.aId, p: w.filled, q: w.empty, at: w.a, halves: [] });
      map.get(key).halves.push(w);
    }
    return [...map.values()].map((f) => {
      const s = f.halves.reduce((t, w) => [t[0] + w.n[0], t[1] + w.n[1]], [0, 0]);
      return { ...f, n: unit(s), half: Math.min(...f.halves.map((w) => w.length)) };
    });
  }

  // Where wall halves of one building meet: at an edge middle (2 halves of one face) or at a cell center (2
  // halves of one cell, or 2 pairs when 2 opposite corners are filled). kind: 'end' (one half, for example at a
  // party wall), 'corner' (bend over 45°), or 'straight'. bend is in degrees.
  function joints(walls) {
    const map = new Map();
    for (const w of walls) {
      for (const [end, id, at, other] of [['a', w.aId, w.a, w.b], ['b', w.bId, w.b, w.a]]) {
        const key = `${w.owner}|${id}`;
        if (!map.has(key)) map.set(key, { owner: w.owner, id, at, center: end === 'b', halves: [] });
        map.get(key).halves.push({ wall: w, dir: unit(sub(other, at)) });
      }
    }
    const out = [];
    for (const j of map.values()) {
      const groups = j.halves.length === 4
        ? [...new Set(j.halves.map((h) => h.wall.filled))].map((f) => j.halves.filter((h) => h.wall.filled === f))
        : [j.halves];
      for (const halves of groups) {
        const bend = halves.length === 2 ? 180 - Math.acos(Math.max(-1, Math.min(1, dot(halves[0].dir, halves[1].dir)))) * 180 / Math.PI : 0;
        const kind = halves.length === 1 ? 'end' : bend > 45 ? 'corner' : 'straight';
        out.push({ ...j, halves, bend, kind });
      }
    }
    return out;
  }

  // Ridge segments: quarter edges with both ends at the top level of the building (1 for rows, 2 for strips).
  function ridges(P, quarters) {
    const map = new Map();
    for (const q of quarters) {
      const top = q.model === 'strip' ? 2 : q.model === 'rows' ? 1 : null;
      if (top === null) continue;
      for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4;
        if (q.heights[i] !== top || q.heights[j] !== top) continue;
        const key = `${q.owner}|${[q.ids[i], q.ids[j]].sort().join('|')}`;
        if (!map.has(key)) map.set(key, { owner: q.owner, a: q.points[i], b: q.points[j], ids: [q.ids[i], q.ids[j]], level: top });
      }
    }
    return [...map.values()];
  }

  function hash(...xs) {
    let h = 2166136261;
    for (const x of xs) {
      h = Math.imul(h ^ (x | 0), 16777619);
      h ^= h >>> 15;
      h = Math.imul(h, 0x2c1b3c6d);
      h ^= h >>> 12;
    }
    return (h >>> 0) / 4294967296;
  }

  // Doors and windows, placed after the buildings: one door for each building on a face that is wide enough,
  // and a window on each other face with `windowChance`. A prop is centered on the edge middle of its face.
  // clear: the room each prop needs on each side of its frame (a post at the cell center, and a margin).
  // doors[b]: { width, height, hinges } for building b.
  // maxWindows 2: a face with room for 2 frames and a gap gets a second window of the same type in 1 of 2 cases.
  // doorClear: the clear room at each side of a door (default: clear). windowChance: a number, or a function of the
  // building. prefer(face): the door goes on a preferred face when one is wide enough (for example a face toward a path).
  function props(town, { unit: u, seed, windowChance, doors, clear = 0.22, doorClear = clear, frame = 0.2, trim = 0.09, maxWindows = 1, gap = 0.3, prefer = null }) {
    const out = [];
    const types = Object.entries(globalThis.HOUSEGEN.WINDOW_TYPES);
    for (const b of town.plan.buildings) {
      const list = town.faces.filter((f) => f.owner === b.id).sort((x, y) => (x.id < y.id ? -1 : 1));
      const room = (f, c = clear) => 2 * (f.half * u - c);
      const door = doors[b.id];
      const fits = list.filter((f) => room(f, doorClear) >= door.width + 2 * frame);
      const preferred = prefer ? fits.filter(prefer) : [];
      const pool = preferred.length ? preferred : fits;
      const doorFace = pool.length ? pool[Math.floor(hash(seed, b.first, 1) * pool.length)] : null;
      if (doorFace) out.push({ kind: 'door', face: doorFace, owner: b.id, width: door.width, height: door.height, hinges: door.hinges });
      for (const f of list) {
        if (f === doorFace) continue;
        const h = hash(seed, b.first, f.p, f.q);
        if (h >= (typeof windowChance === 'function' ? windowChance(b) : windowChance)) continue;
        const ok = types.filter(([, t]) => t.width + 2 * trim <= room(f));
        if (!ok.length) continue;
        const [type, t] = ok[Math.floor(hash(seed, f.p, f.q, 7) * ok.length)];
        const count = maxWindows > 1 && 2 * (t.width + 2 * trim) + gap <= room(f) && hash(seed, f.p, f.q, 9) < 0.5 ? 2 : 1;
        for (let k = 0; k < count; k++) out.push({ kind: 'window', face: f, owner: b.id, type, ...t });
      }
    }
    return out;
  }

  // The centers (x across a wall piece of this width, 0 in the middle) of openings in one wall piece: the free
  // room between `clear` at both ends and the frames (gap apart) is shared out evenly before, between, and
  // after them. frame(kind): the frame width on each side of an opening.
  function placeOpenings(openings, width, { clear, gap, frame }) {
    const outer = openings.map((o) => o.width / 2 + frame(o.kind));
    const free = Math.max(0, width - 2 * clear - 2 * outer.reduce((s, x) => s + x, 0) - gap * (openings.length - 1));
    const share = free / (openings.length + 1);
    let x = -width / 2 + clear;
    return outer.map((o, k) => {
      x += share + (k > 0 ? gap : 0) + o;
      const at = x;
      x += o;
      return at;
    });
  }

  const KEYS = [0, 1 * 16 + 2, 2 * 16 + 1, 1 * 16 + 1, 2 * 16 + 4, 3];
  const family = (key) => key >> 4;

  function lonely(board, p) {
    const g = board.grid;
    return G.fillable(g, p) && board.key(p) === null && g.neighbors[p].every((q) => board.key(q) === null);
  }

  function randomStart(board, rng) {
    for (let i = 0; i < 80; i++) {
      const p = rng.below(board.grid.points.length);
      if (lonely(board, p)) return p;
    }
    return null;
  }

  // A 2-wide building: a chain of `length` cells, each entered through the edge opposite the one it was left by.
  function fillStrip(board, rng, key, length) {
    const g = board.grid;
    let a = randomStart(board, rng);
    if (a === null) return;
    const options = g.neighbors[a].filter((q) => lonely(board, q));
    if (!options.length) return;
    let b = options[rng.below(options.length)];
    const cells = g.cellsOf[a].filter((c) => g.cells[c].includes(b));
    if (!cells.length) return;
    let cell = cells[rng.below(cells.length)];
    const points = [a, b];
    for (let i = 0; i < length; i++) {
      const c = g.cells[cell];
      const ia = c.indexOf(a);
      const ib = c.indexOf(b);
      const [na, nb] = (ia + 1) % 4 === ib ? [c[(ia + 3) % 4], c[(ib + 1) % 4]] : [c[(ia + 1) % 4], c[(ib + 3) % 4]];
      if (!lonely(board, na) || !lonely(board, nb)) break;
      points.push(na, nb);
      const next = g.cellsOf[na].find((x) => x !== cell && g.cells[x].includes(nb));
      [a, b] = [na, nb];
      if (next === undefined) break;
      cell = next;
    }
    if (points.length >= 4) points.forEach((p) => board.set(p, key));
  }

  // A 1-wide building that mostly runs straight along grid lines.
  function fillRow(board, rng, key, length) {
    const g = board.grid;
    const start = randomStart(board, rng);
    if (start === null) return;
    const points = [start];
    let previous = null;
    let at = start;
    for (let i = 1; i < length; i++) {
      const line = previous === null ? null : G.opposite(g, at, previous);
      const straight = line !== null && rng.next() < 0.75 ? line : null;
      const options = g.neighbors[at].filter((q) => lonely(board, q) && !points.includes(q));
      let next;
      if (straight !== null && options.includes(straight)) next = straight;
      else if (options.length) next = options[rng.below(options.length)];
      else break;
      points.push(next);
      previous = at;
      at = next;
    }
    points.forEach((p) => board.set(p, key));
  }

  // A compact wheat field of `size` points: it grows from a free point, each time onto the free point with the
  // most field neighbors.
  function fillField(board, rng, key, size) {
    const g = board.grid;
    const start = randomStart(board, rng);
    if (start === null) return;
    const points = [start];
    board.set(start, key);
    while (points.length < size) {
      const options = [...new Set(points.flatMap((p) => g.neighbors[p]))].filter((q) => G.fillable(g, q) && board.key(q) === null);
      if (!options.length) break;
      const score = (q) => g.neighbors[q].filter((r) => board.key(r) === key).length + rng.next() * 0.5;
      const next = options.reduce((best, q) => (score(q) > score(best) ? q : best));
      board.set(next, key);
      points.push(next);
    }
  }

  // 2-wide strips and 1-wide rows with different keys (the demo of scenes.rs without the blobs), some strips as
  // barns, and 3 wheat fields. A strip that bends at a point where 3 or 5 cells meet can become a terrace; the demo
  // removes those.
  // gridKind: 'square' (22 × 22), 'warped' (the same grid bent by warp = { amount, scale }), or 'townscaper'.
  function demo(gridKind, gridSeed, townSeed, warp = { amount: 0.4, scale: 10 }) {
    const grid = gridKind === 'square' ? G.square(22)
      : gridKind === 'warped' ? G.warped(22, gridSeed, warp.amount, warp.scale) : G.townscaper(6, 2.0, gridSeed, 60);
    const board = G.board(grid);
    const rng = G.lcg(BigInt(townSeed) * 31n + 7n);
    const withKind = (key, kind) => (key & ~15) | kind;
    for (let i = 0; i < 10; i++) fillStrip(board, rng, i % 4 === 1 ? withKind(KEYS[i % KEYS.length], BARN) : KEYS[i % KEYS.length], 1 + rng.below(5));
    for (let i = 0; i < 8; i++) fillRow(board, rng, KEYS[(i + 2) % KEYS.length], 2 + rng.below(5));
    for (let i = 0; i < 3; i++) fillField(board, rng, withKind(KEYS[i], FIELD), 6 + rng.below(7));
    for (const b of plan(board).buildings) if (b.model === 'terrace') b.points.forEach((p) => board.set(p, null));
    return board;
  }

  // Fixed shapes on a square grid: a straight row, an L, a T, a strip, 3 joined neighbors, and a row in front
  // of a door (to check that a prop does not cut walls in front of it).
  function test() {
    const size = 15;
    const board = G.board(G.square(size));
    const put = (key, cells) => cells.forEach(([i, j]) => board.set(j * size + i, key));
    put(0, [[2, 2], [3, 2], [4, 2], [5, 2]]);
    put(17, [[8, 2], [9, 2], [10, 2], [8, 3], [8, 4]]);
    put(33, [[2, 6], [3, 6], [4, 6], [5, 6], [6, 6], [4, 7], [4, 8]]);
    put(1, [[8, 7], [9, 7], [10, 7], [11, 7], [8, 8], [9, 8], [10, 8], [11, 8]]);
    put(2, [[2, 11], [3, 11], [4, 11]]);
    put(18, [[5, 11], [6, 11]]);
    put(35, [[7, 11], [8, 11], [9, 11]]);
    put(3, [[8, 13], [9, 13], [10, 13], [11, 13]]);
    return board;
  }

  // 9 houses of 1 point each (1 × 1 unit), 4 units apart, with different keys (so different styles), paths in a '#'
  // between them, and trees (from a fixed seed): the paths cut the board into 9 blocks; a block gets a grove of 3 to 8
  // connected points (6 in 10) or 1 or 2 single trees, about 6 in 10 of them pines. No tree stands on a path, a house,
  // or a point next to a house, so the doors and their branch paths stay clear.
  function units() {
    const size = 15;
    const board = G.board(G.square(size));
    [3, 7, 11].forEach((j, r) => [3, 7, 11].forEach((i, c) => board.set(j * size + i, KEYS[(r * 3 + c) % KEYS.length] + 16 * r)));
    for (let k = 1; k <= 13; k++) [5, 9].forEach((m) => [m * size + k, k * size + m].forEach((p) => board.set(p, PATH)));
    const g = board.grid;
    const rng = G.lcg(97n);
    const house = (p) => board.key(p) !== null && kindOf(board.key(p)) < PATH;
    const free = (p) => G.fillable(g, p) && board.key(p) === null && !g.neighbors[p].some(house);
    const tree = () => (rng.next() < 0.6 ? PINE : BLOCKY);
    const spans = [[1, 4], [6, 8], [10, 13]];
    for (const [j0, j1] of spans) {
      for (const [i0, i1] of spans) {
        const inBlock = (p) => p % size >= i0 && p % size <= i1 && Math.floor(p / size) >= j0 && Math.floor(p / size) <= j1;
        const open = [];
        for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) if (free(j * size + i)) open.push(j * size + i);
        if (!open.length) continue;
        if (rng.next() < 0.6) {
          const want = 3 + rng.below(6);
          const grove = [open[rng.below(open.length)]];
          board.set(grove[0], tree());
          while (grove.length < want) {
            const next = [...new Set(grove.flatMap((p) => g.neighbors[p]))].filter((q) => inBlock(q) && free(q));
            if (!next.length) break;
            const q = next[rng.below(next.length)];
            board.set(q, tree());
            grove.push(q);
          }
        } else {
          const count = 1 + rng.below(2);
          for (let k = 0; k < count; k++) {
            const left = open.filter(free);
            if (left.length) board.set(left[rng.below(left.length)], tree());
          }
        }
      }
    }
    return board;
  }

  globalThis.TOWN = { plan, build, fields, paths, people, trees, camps, props, placeOpenings, demo, test, units, hash, family, kindOf, isField, isPath, isTree, isCamp, KEYS, PATH, BARN, FIELD, PINE, BLOCKY, LUMBER };
})();

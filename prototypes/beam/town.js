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
  // field, 8 a pine tree, 9 a blocky tree, 10 to 14 the industries: a lumber camp, a sawmill, a furniture shop, a windmill,
  // a bakery.
  const PATH = 5;
  const BARN = 6;
  const FIELD = 7;
  const PINE = 8;
  const BLOCKY = 9;
  const LUMBER = 10;
  const SAWMILL = 11;
  const SHOP = 12;
  const MILL = 13;
  const BAKERY = 14;
  // The number of props of each industry, on the free points next to it.
  const INDUSTRY_PROPS = { [LUMBER]: 3, [SAWMILL]: 3, [SHOP]: 2, [MILL]: 2, [BAKERY]: 2 };
  const kindOf = (key) => key & 15;
  const isField = (key) => key !== null && kindOf(key) === FIELD;
  const isPath = (key) => key !== null && kindOf(key) === PATH;
  const isTree = (key) => key !== null && (kindOf(key) === PINE || kindOf(key) === BLOCKY);
  const isIndustry = (key) => key !== null && kindOf(key) in INDUSTRY_PROPS;
  // The board as the buildings see it: field, path, tree, and industry points are empty (an industry is built on its
  // own, from the wall pieces of the town kit).
  const solid = (board) => ({ grid: board.grid, key: (p) => { const k = board.key(p); return isField(k) || isPath(k) || isTree(k) || isIndustry(k) ? null : k; } });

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

  // Inset and turn, on the records of build (grid units). Each open side of a building moves `inset` in from its grid
  // line, and each outline vertex goes to where its 2 moved sides meet. Where an outside wall ends at a party wall, its
  // end slides along the party wall line, so joined buildings still meet on the line. Then a building with no party
  // wall turns about the middle of its outline by a random angle up to `turn` (radians), less if a wall vertex would
  // come closer than `margin` to the edge of the squares of its points. With inset 0 and turn 0 nothing moves.
  function inset(town, { inset: d = 0, turn = 0, seed = 0, margin = 0 } = {}) {
    const g = town.grid;
    const moves = new Map();
    const setMove = (w, end, m) => moves.set(w, { ...(moves.get(w) ?? { a: [0, 0], b: [0, 0] }), [end]: m });
    const off = (n) => [-n[0] * d, -n[1] * d];
    for (const j of town.joints) {
      let m;
      if (j.halves.length === 2) {
        const [n1, n2] = j.halves.map((h) => h.wall.n);
        m = Math.abs(dot(n1, n2)) > 0.5 ? off(n1) : off([n1[0] + n2[0], n1[1] + n2[1]]);
      } else {
        const w = j.halves[0].wall;
        const ps = town.parties.filter((p) => p.cell === w.cell && p.owners.includes(w.owner));
        m = !ps.length || ps.some((p) => Math.abs(dot(unit(sub(p.b, p.a)), w.n)) > 0.5) ? off(w.n) : [0, 0];
      }
      j.halves.forEach((h) => setMove(h.wall, j.center ? 'b' : 'a', m));
    }
    const moved = (w, end) => {
      const m = moves.get(w)?.[end] ?? [0, 0];
      return [w[end][0] + m[0], w[end][1] + m[1]];
    };
    let walls = town.walls.map((w) => ({ ...w, a: moved(w, 'a'), b: moved(w, 'b') }));
    const inCell = new Map();
    const atMid = new Map();
    for (const w of walls) {
      const key = `${w.owner}|${w.cell}`;
      inCell.set(key, [...(inCell.get(key) ?? []), w]);
      atMid.set(`${w.owner}|${w.aId}`, w.a);
    }
    const centerOf = (owner, cell, filled) => {
      const ws = inCell.get(`${owner}|${cell}`);
      return ws ? (ws.find((w) => w.filled === filled) ?? ws[0]).b : null;
    };
    const parties = town.parties.map((p) => {
      const dir = unit(sub(p.b, p.a));
      const ends = p.owners.map((o, k) => centerOf(o, p.cell, g.cells[p.cell][(p.edge + k) % 4])).filter(Boolean);
      const along = ends.find((e) => {
        const v = sub(e, p.b);
        return len(v) > 1e-12 && Math.abs(v[0] * dir[1] - v[1] * dir[0]) < 1e-9;
      });
      return along ? { ...p, b: along } : p;
    });
    const partyCenter = new Map();
    parties.forEach((p) => p.owners.forEach((o) => partyCenter.set(`${o}|${p.cell}`, p.b)));
    let quarters = town.quarters.map((q) => {
      const mids = (i) => atMid.get(`${q.owner}|${q.ids[i]}`) ?? q.points[i];
      const center = centerOf(q.owner, q.cell, g.cells[q.cell][q.k]) ?? partyCenter.get(`${q.owner}|${q.cell}`) ?? q.points[2];
      return { ...q, points: [q.points[0], mids(1), center, mids(3)] };
    });

    const joined = new Set(town.parties.flatMap((p) => p.owners));
    const R = (t, v) => [v[0] * Math.cos(t) - v[1] * Math.sin(t), v[0] * Math.sin(t) + v[1] * Math.cos(t)];
    const turns = town.plan.buildings.map((b) => {
      if (!turn || joined.has(b.id)) return null;
      const vs = walls.filter((w) => w.owner === b.id).flatMap((w) => [w.a, w.b]);
      if (!vs.length) return null;
      const [xs, zs] = [vs.map((v) => v[0]), vs.map((v) => v[1])];
      const c = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...zs) + Math.max(...zs)) / 2];
      const squares = b.points.map((p) => g.points[p]);
      const inside = (q) => squares.some(([x, z]) => Math.abs(q[0] - x) <= 0.5 + 1e-9 && Math.abs(q[1] - z) <= 0.5 + 1e-9);
      const corners = [[0, 0], [margin, margin], [margin, -margin], [-margin, margin], [-margin, -margin]];
      const fits = (t) => vs.every((v) => {
        const r = R(t, sub(v, c));
        return corners.every(([dx, dz]) => inside([c[0] + r[0] + dx, c[1] + r[1] + dz]));
      });
      let t = (2 * hash(seed, b.first, 31) - 1) * turn;
      for (let i = 0; i < 40 && !fits(t); i++) t *= 0.85;
      return fits(t) ? { c, t } : null;
    });
    const rot = (owner, v) => {
      const T = turns[owner];
      if (!T) return v;
      const r = R(T.t, sub(v, T.c));
      return [T.c[0] + r[0], T.c[1] + r[1]];
    };
    walls = walls.map((w) => (turns[w.owner] ? { ...w, a: rot(w.owner, w.a), b: rot(w.owner, w.b), n: R(turns[w.owner].t, w.n) } : w));
    walls.forEach((w) => (w.length = len(sub(w.b, w.a))));
    quarters = quarters.map((q) => (turns[q.owner] ? { ...q, points: q.points.map((v) => rot(q.owner, v)) } : q));
    const pointOf = new Map();
    quarters.forEach((q) => q.ids.forEach((id, i) => pointOf.set(`${q.owner}|${id}`, q.points[i])));
    const ridgeList = town.ridges.map((r) => ({ ...r, a: pointOf.get(`${r.owner}|${r.ids[0]}`) ?? r.a, b: pointOf.get(`${r.owner}|${r.ids[1]}`) ?? r.b }));
    return { ...town, walls, parties, quarters, faces: faces(walls), joints: joints(walls), ridges: ridgeList, turns: turns.map((T) => T?.t ?? 0) };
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

  // Industries: each industry point, its kind, its front (the neighbor it faces: a path point, else a free point next
  // to a path, else a free point, else any neighbor; ties from the hash of the point), and its props (the free
  // neighbors other than the front, in neighbor order, as many as the kind has props).
  function industries(board) {
    const g = board.grid;
    const free = (q) => G.fillable(g, q) && board.key(q) === null;
    const rank = (q) => (isPath(board.key(q)) ? 0 : free(q) && g.neighbors[q].some((r) => isPath(board.key(r))) ? 1 : free(q) ? 2 : 3);
    return g.points.map((_, p) => p).filter((p) => isIndustry(board.key(p))).map((p) => {
      const kind = kindOf(board.key(p));
      const best = Math.min(...g.neighbors[p].map(rank));
      const options = g.neighbors[p].filter((q) => rank(q) === best);
      const front = options[Math.floor(hash(p, 51) * options.length)];
      const props = g.neighbors[p].filter((q) => q !== front && free(q)).slice(0, INDUSTRY_PROPS[kind]);
      return { p, kind, front, props };
    });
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
        out.push({ ...j, at: j.center ? halves[0].wall.b : halves[0].wall.a, halves, bend, kind });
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
  // avoid(face): no door on such a face when another face is wide enough (for example a face toward the props of an
  // industry).
  function props(town, { unit: u, seed, windowChance, doors, clear = 0.22, doorClear = clear, frame = 0.2, trim = 0.09, maxWindows = 1, gap = 0.3, prefer = null, avoid = null }) {
    const out = [];
    const types = Object.entries(globalThis.HOUSEGEN.WINDOW_TYPES);
    for (const b of town.plan.buildings) {
      const list = town.faces.filter((f) => f.owner === b.id).sort((x, y) => (x.id < y.id ? -1 : 1));
      const room = (f, c = clear) => 2 * (f.half * u - c);
      const door = doors[b.id];
      const wide = list.filter((f) => room(f, doorClear) >= door.width + 2 * frame);
      const clearOf = avoid ? wide.filter((f) => !avoid(f)) : wide;
      const fits = clearOf.length ? clearOf : wide;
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
  function demo(townSeed) {
    const board = G.board(G.square(22));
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

  // 8 houses of 1 point each (1 × 1 unit), a farm, and the 5 industries, with different keys (so different styles), paths
  // in a '#' between them, and trees (from a fixed seed). The houses are 4 units apart. The farm, in the bottom-right
  // block: a 1-point barn in family 0 (red) where the ninth house was, and a wheat field of 5 points on its far side. The
  // industries stand by chain, each with its front on a path: the logs chain down the left column, each beside a house
  // (the lumber camp beside a grove at the back, the sawmill, the furniture shop at the front), and the windmill in the
  // farm block beside the barn, facing west, so its sails (on the right gable) face the camera, and the bakery in the
  // middle block in front of the middle house, facing the camera, with its oven on the east side. The paths cut the board
  // into 9 blocks; a block gets a grove of 3 to 8 connected points (6 in 10, and always 8 in the block of a lumber camp,
  // from the open point nearest the camp) or 1 or 2 single trees, about 6 in 10 of them pines. No tree stands on a path,
  // a building, or a point next to a building or industry, so the doors, the props, and the branch paths stay clear, and
  // no tree closes off an empty point next to one from the paths.
  function units() {
    const size = 15;
    const board = G.board(G.square(size));
    [3, 7, 11].forEach((j, r) => [3, 7, 11].forEach((i, c) => board.set(j * size + i, KEYS[(r * 3 + c) % KEYS.length] + 16 * r)));
    board.set(11 * size + 11, BARN);
    [[12, 12], [13, 12], [11, 13], [12, 13], [13, 13]].forEach(([i, j]) => board.set(j * size + i, FIELD));
    [[4, 2, LUMBER], [2, 8, SAWMILL], [4, 13, SHOP], [10, 12, MILL], [7, 8, BAKERY]].forEach(([i, j, kind]) => board.set(j * size + i, kind));
    for (let k = 1; k <= 13; k++) [5, 9].forEach((m) => [m * size + k, k * size + m].forEach((p) => board.set(p, PATH)));
    const g = board.grid;
    const rng = G.lcg(97n);
    const house = (p) => board.key(p) !== null && (kindOf(board.key(p)) < PATH || kindOf(board.key(p)) === BARN || isIndustry(board.key(p)));
    const tried = new Set();
    const free = (p) => !tried.has(p) && G.fillable(g, p) && board.key(p) === null && !g.neighbors[p].some(house);
    const tree = () => (rng.next() < 0.6 ? PINE : BLOCKY);
    const empty = (p) => G.fillable(g, p) && board.key(p) === null;
    const reached = () => {
      const seen = new Set(g.points.map((_, p) => p).filter((p) => isPath(board.key(p))));
      const queue = [...seen];
      while (queue.length) {
        for (const q of g.neighbors[queue.pop()]) {
          if (!seen.has(q) && empty(q)) {
            seen.add(q);
            queue.push(q);
          }
        }
      }
      return seen;
    };
    const before = reached();
    const sealed = () => {
      const seen = reached();
      return g.points.some((_, p) => empty(p) && before.has(p) && !seen.has(p) && g.neighbors[p].some(house));
    };
    const plant = (p) => {
      tried.add(p);
      board.set(p, tree());
      if (!sealed()) return true;
      board.set(p, null);
      return false;
    };
    const spans = [[1, 4], [6, 8], [10, 13]];
    for (const [j0, j1] of spans) {
      for (const [i0, i1] of spans) {
        const inBlock = (p) => p % size >= i0 && p % size <= i1 && Math.floor(p / size) >= j0 && Math.floor(p / size) <= j1;
        const open = [];
        for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) if (free(j * size + i)) open.push(j * size + i);
        if (!open.length) continue;
        const camp = g.points.findIndex((_, p) => inBlock(p) && kindOf(board.key(p) ?? 0) === LUMBER);
        if (camp >= 0 || rng.next() < 0.6) {
          const want = camp >= 0 ? 8 : 3 + rng.below(6);
          const gap = (p) => Math.hypot(g.points[p][0] - g.points[camp][0], g.points[p][1] - g.points[camp][1]);
          const start = camp >= 0 ? open.reduce((a, b) => (gap(b) < gap(a) ? b : a)) : open[rng.below(open.length)];
          const grove = plant(start) ? [start] : [];
          while (grove.length && grove.length < want) {
            const next = [...new Set(grove.flatMap((p) => g.neighbors[p]))].filter((q) => inBlock(q) && free(q));
            if (!next.length) break;
            const q = next[rng.below(next.length)];
            if (plant(q)) grove.push(q);
          }
        } else {
          const count = 1 + rng.below(2);
          for (let k = 0; k < count; k++) {
            const left = open.filter(free);
            if (left.length) plant(left[rng.below(left.length)]);
          }
        }
      }
    }
    return board;
  }

  globalThis.TOWN = { plan, build, inset, fields, paths, people, trees, industries, props, placeOpenings, demo, test, units, hash, family, kindOf, isField, isPath, isTree, isIndustry, KEYS, PATH, BARN, FIELD, PINE, BLOCKY, LUMBER, SAWMILL, SHOP, MILL, BAKERY, INDUSTRY_PROPS };
})();

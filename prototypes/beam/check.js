require('./beam.js');
const { beamTriangles, normals } = globalThis.BEAM;

let failed = 0;
const expect = (ok, message) => {
  if (!ok) {
    failed++;
    console.log('FAIL ' + message);
  }
};

const key = (p) => p.map((v) => Math.round(v * 1e5)).join(',');
const base = { width: 0.25, height: 0.25, length: 2, bevel: 0.03, segments: 1, lengthSegments: 1 };

for (const segments of [1, 2, 4]) {
  for (const lengthSegments of [1, 5]) {
    const s = { ...base, segments, lengthSegments };
    const tris = beamTriangles(s);
    const edges = new Map();
    for (const t of tris) {
      for (let k = 0; k < 3; k++) {
        const e = key(t[k]) + '>' + key(t[(k + 1) % 3]);
        edges.set(e, (edges.get(e) || 0) + 1);
      }
    }
    const closed = [...edges.keys()].every((e) => {
      const [a, b] = e.split('>');
      return edges.get(e) === 1 && edges.get(b + '>' + a) === 1;
    });
    expect(closed, `segments ${segments}, length segments ${lengthSegments}: closed, with every edge used once in each direction`);
    const inside = tris.every((t) => t.every((p) => Math.abs(p[0]) <= 0.125 + 1e-9 && Math.abs(p[1]) <= 0.125 + 1e-9 && Math.abs(p[2]) <= 1 + 1e-9));
    expect(inside, `segments ${segments}: all points inside the beam size`);
  }
}

const tris = beamTriangles(base);
const top = tris.map((t, i) => [t, i]).filter(([t]) => t.every((p) => Math.abs(p[1] - 0.125) < 1e-9));
const angle = (n) => (Math.acos(Math.min(1, n[1])) * 180) / Math.PI;
const worst = (mode, power) => {
  const ns = normals(tris, mode, power);
  return Math.max(...top.flatMap(([, i]) => ns[i].map(angle)));
};
expect(worst('flat') < 0.01, 'flat normals: the top face points straight up');
expect(worst('smooth') > 20, `smooth normals: the top face bends at its edges (${worst('smooth').toFixed(1)}°)`);
expect(worst('weighted', 4) < 0.5, `weighted normals: the top face stays flat (${worst('weighted', 4).toFixed(2)}°)`);

require('./wall.js');
const WALL = globalThis.WALL;
const wall = WALL.layout();
const s = wall.settings;
expect(wall.panels.length === 5, `the wall has 5 plaster panels (${wall.panels.length})`);
expect(wall.panels.every((p) => WALL.area(p) > 0), 'every panel is counterclockwise with a positive area');
const bay = (s.width / 2 - s.post - s.post / 2) * (s.railY - s.sill);
const split = WALL.area(wall.panels[0]) + WALL.area(wall.panels[1]);
expect(split < bay && split > 0.6 * bay, `the brace takes a strip out of its opening (${split.toFixed(3)} of ${bay.toFixed(3)} m²)`);

for (const poly of wall.panels) {
  const d = WALL.panelData(poly, 0, 1, 1);
  const n = d.positions.length / 3;
  let onEdge = true;
  let inside = true;
  for (let v = 0; v < n; v++) {
    const all = [...d.edgeA.slice(v * 3, v * 3 + 3), ...d.edgeB.slice(v * 3, v * 3 + 3)];
    if (Math.min(...all) > 1e-6) onEdge = false;
    if (Math.min(...all) < -1e-6) inside = false;
  }
  expect(onEdge && inside, `panel with ${poly.length} corners: each vertex lies on an edge and inside all others`);
  const centroid = poly.reduce((c, p) => [c[0] + p[0] / poly.length, c[1] + p[1] / poly.length], [0, 0]);
  const tri = [0, 1, 2].map((k) => d.positions.slice(k * 3, k * 3 + 2));
  const lerp = (arr) => [0, 1, 2].map((c) => (arr[c] + arr[3 + c] + arr[6 + c]) / 3);
  const mid = [(tri[0][0] + tri[1][0] + tri[2][0]) / 3, (tri[0][1] + tri[1][1] + tri[2][1]) / 3];
  const direct = poly.slice(0, 3).map((a, i) => {
    const b = poly[(i + 1) % poly.length];
    const e = [b[0] - a[0], b[1] - a[1]];
    const l = Math.hypot(e[0], e[1]);
    return ((mid[0] - a[0]) * -e[1] + (mid[1] - a[1]) * e[0]) / l;
  });
  const interpolated = lerp(d.edgeA);
  expect(direct.every((x, i) => Math.abs(x - interpolated[i]) < 1e-9), `panel with ${poly.length} corners: interpolated edge distances are exact (${centroid.map((c) => c.toFixed(2))})`);
}

const convex = (poly) => poly.every((a, i) => {
  const b = poly[(i + 1) % poly.length];
  const c = poly[(i + 2) % poly.length];
  return (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) >= -1e-9;
});
const insidePoly = (poly, p) => poly.every((a, i) => {
  const b = poly[(i + 1) % poly.length];
  return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 1e-9;
});
const clearOf = (panels, o) => {
  for (let i = 1; i < 10; i++) {
    for (let j = 1; j < 10; j++) {
      const p = [o.x0 + ((o.x1 - o.x0) * i) / 10, o.y0 + ((o.y1 - o.y0) * j) / 10];
      if (panels.some((poly) => insidePoly(poly, p))) return false;
    }
  }
  return true;
};
const B = WALL.BARN;
const pitch = (50 * Math.PI) / 180;
const front = WALL.barnWall({ ...B, width: 2.64 }, { corners: false, door: { width: 1.5, height: 1.8 } });
const gableB = WALL.barnGable({ ...B, width: 2.64 }, 3.0, pitch, 0.22, { width: 0.7, height: 0.6, sill: 0.3 });
const plainGable = WALL.barnGable({ ...B, width: 2.64 }, 3.0, pitch, 0.22);
const long = WALL.barnWall({ ...B, width: 3.8 });
for (const [name, l] of [['barn front wall', front], ['barn loft gable', gableB], ['barn plain gable', plainGable], ['barn long wall', long]]) {
  expect(l.panels.length > 0 && l.panels.every((p) => WALL.area(p) > 0 && convex(p)), `${name}: ${l.panels.length} panels, all convex and counterclockwise`);
  if (l.opening) expect(clearOf(l.panels, l.opening), `${name}: no panel covers the opening`);
}
expect(front.panels.length === 5, `barn front wall: 4 panels beside the door and 1 above it (${front.panels.length})`);
const under = (x) => B.height + (1.5 - Math.abs(x)) * Math.tan(pitch);
expect(gableB.panels.every((p) => p.every(([x, y]) => y <= under(x) + 1e-9)), 'barn loft gable: every panel stays under the roof line');

require('./wheat.js');
const WHEAT = globalThis.WHEAT;
for (const shape of ['blade', 'spike']) {
  for (const segments of [1, 3]) {
    for (const ear of [false, true]) {
      const o = { ...WHEAT.DEFAULT, shape, segments, ear };
      const t = WHEAT.stalk(o);
      const name = `wheat ${shape}, ${segments} segment(s)${ear ? ', ear' : ''}`;
      expect(t.triangles === WHEAT.trianglesPerStalk(o), `${name}: ${t.triangles} triangles (expected ${WHEAT.trianglesPerStalk(o)})`);
      expect(t.positions.every(Number.isFinite), `${name}: all positions are finite`);
      const ys = t.positions.filter((_, i) => i % 3 === 1);
      const top = o.height + (ear ? o.awn : 0);
      expect(Math.min(...ys) > -o.width / 2 && Math.max(...ys) <= top + 1e-9, `${name}: all points between half a root width under the ground and the stalk height (with the awn)`);
      expect(t.along.length === t.positions.length / 3 && t.along.every((a) => a >= 0 && a <= 1), `${name}: one root-to-tip value per vertex, from 0 to 1`);
      const up = t.normals.filter((_, i) => i % 3 === 1);
      expect(up.every((y) => y >= o.normalUp - 1e-9), `${name}: every normal points up by at least the up blend`);
    }
  }
}
const earSteps = WHEAT.steps({ ...WHEAT.DEFAULT, ear: true });
const earWidest = Math.max(...earSteps.map((s) => s.w));
expect(earWidest > WHEAT.DEFAULT.stemWidth * 2, `the ear is wider than the stem (${earWidest.toFixed(3)} m)`);
const rib = WHEAT.ribbon({ ...WHEAT.DEFAULT, ear: true });
const ribRows = rib.positions.length / 6;
expect(rib.triangles === 2 * (ribRows - 1) && rib.index.length === 6 * (ribRows - 1), `ribbon: 2 triangles per step (${rib.triangles} for ${ribRows} rows)`);
const ribTop = rib.rib.filter((_, i) => i % 2 === 1);
expect(Math.abs(Math.max(...ribTop) - (WHEAT.DEFAULT.height + WHEAT.DEFAULT.awn)) < 1e-9, 'ribbon: it runs from the root to the end of the awn');
const earHalf = Math.max(...rib.rib.filter((_, i) => i % 2 === 0));
expect(earHalf >= WHEAT.DEFAULT.earWidth / 2, `ribbon: it is wider than half the ear over the ear (${earHalf.toFixed(3)} m)`);
expect(WHEAT.stalk({ shape: 'blade', segments: 1 }).triangles === 2, 'a blade with 1 segment is 2 triangles');
expect(WHEAT.stalk({ shape: 'spike', segments: 1 }).triangles === 3, 'a spike with 1 segment is 3 triangles');

const houseFront = { ...WALL.DEFAULT, width: 2.2 };
for (const offset of [-1, -0.5, 0, 0.35, 0.6, 1]) {
  const l = WALL.layout(houseFront, { corners: false, door: { width: 0.8, height: 1.25, offset } });
  const o = l.opening;
  expect(l.panels.every((p) => WALL.area(p) > 0 && convex(p)), `house door at offset ${offset}: all panels convex and counterclockwise`);
  expect(clearOf(l.panels, o), `house door at offset ${offset}: no panel covers the door`);
  expect(o.x0 >= -1.1 - 1e-9 && o.x1 <= 1.1 + 1e-9, `house door at offset ${offset}: the door stays inside the wall`);
  const bays = [o.x0 - WALL.DEFAULT.post + 1.1, 1.1 - o.x1 - WALL.DEFAULT.post];
  expect(bays.every((b) => b >= 0.25 - 1e-9 || b <= -WALL.DEFAULT.post + 1e-9), `house door at offset ${offset}: no bay narrower than 25 cm`);
}

require('./housegen.js');
const G = globalThis.HOUSEGEN;
const inRange = (v, [a, b]) => v >= a - 1e-9 && v <= b + 1e-9;
const problems = new Set();
for (let seed = 1; seed <= 200; seed++) {
  const spec = G.generate(seed);
  const again = G.generate(seed);
  if (JSON.stringify(spec) !== JSON.stringify(again)) problems.add('the same seed gives the same house');
  for (const key of ['width', 'depth', 'wallHeight', 'post', 'rough']) if (!inRange(spec[key], G.RANGES[key])) problems.add(`${key} in its range`);
  if (!inRange(spec.roof.pitch, G.RANGES.pitch) || !inRange(spec.roof.sag, G.RANGES.sag)) problems.add('roof pitch and sag in their ranges');
  if (!G.RIDGES[spec.roof.covering].includes(spec.roof.ridge)) problems.add('the ridge type fits the covering');
  const doors = spec.openings.filter((o) => o.kind === 'door');
  if (doors.length !== 1) problems.add('exactly one door');
  if (!inRange(doors[0].width, G.RANGES.doorWidth) || !inRange(doors[0].height, G.RANGES.doorHeight)) problems.add('door size in its range');
  const p = spec.post;
  const base = { ...WALL.DEFAULT, sill: 0, post: p, plate: 0.85 * p, rail: 0.75 * p, brace: 0.65 * p, railY: spec.railY, height: spec.wallHeight };
  for (const wall of ['front', 'back', 'left', 'right']) {
    const own = spec.openings.filter((o) => o.wall === wall);
    const span = G.wallSpan(spec, wall);
    const outer = (o) => o.width / 2 + G.frame(spec, o.kind);
    if (!own.every((o) => Math.abs(o.x) + outer(o) <= span + 1e-9)) problems.add('every opening stays inside its wall');
    for (let i = 0; i < own.length; i++) {
      for (let j = i + 1; j < own.length; j++) {
        if (Math.abs(own[i].x - own[j].x) < outer(own[i]) + outer(own[j]) - 1e-9) problems.add('no openings overlap');
      }
    }
    const long = wall === 'left' || wall === 'right';
    const l = WALL.openWall({ ...base, width: long ? spec.depth : spec.width - 2 * G.WALL_DEPTH }, { corners: long, style: spec.style, braces: spec.braces, openings: own });
    if (!l.panels.every((poly) => WALL.area(poly) > 0 && convex(poly))) problems.add('every openWall panel is convex and counterclockwise');
    if (!l.openings.every((o) => clearOf(l.panels, o))) problems.add('no openWall panel covers an opening');
    if (l.openings.length !== own.length) problems.add('openWall returns every opening');
  }
}
expect(problems.size === 0, `random houses, 200 seeds: ${problems.size ? [...problems].join('; ') + ' FAILED' : 'all good'}`);
const styles = new Set();
const coverings = new Set();
const doorWalls = new Set();
let windows = 0;
for (let seed = 1; seed <= 200; seed++) {
  const spec = G.generate(seed);
  styles.add(spec.style);
  coverings.add(spec.roof.covering);
  spec.openings.forEach((o) => (o.kind === 'door' ? doorWalls.add(o.wall) : windows++));
}
expect(styles.size === 3 && coverings.size === 3 && doorWalls.size === 3 && windows > 200, `random houses use every style (${styles.size}), covering (${coverings.size}), and door wall (${doorWalls.size}), with ${windows} windows in 200 houses`);
{
  const counter = WALL.openWall({ ...WALL.DEFAULT, sill: 0, width: 2.15, height: 2.2 }, { corners: false, style: 'timber', openings: [{ kind: 'window', x: 0, width: 1.14, height: 0.63, sill: 0.7, open: true }] });
  const [o] = counter.openings;
  expect(o.open === true && counter.panels.every((p) => WALL.area(p) > 0 && convex(p)) && clearOf(counter.panels, o),
    'an open window (the bakery counter): marked open, and its panels are convex and stay outside the opening');
}

require('./grid.js');
require('./town.js');
const { GRID, TOWN } = globalThis;
const sq = GRID.square(10);
const pid = (i, j) => j * 10 + i;
expect(GRID.opposite(sq, pid(4, 4), pid(5, 4)) === pid(3, 4), 'square grid: the opposite of east is west');
const sqBoard = (points, key = 0) => {
  const b = GRID.board(GRID.square(10));
  points.forEach(([i, j]) => b.set(pid(i, j), key));
  return b;
};
const block = (x0, x1, y0, y1) => Array.from({ length: (x1 - x0) * (y1 - y0) }, (_, n) => [x0 + (n % (x1 - x0)), y0 + Math.floor(n / (x1 - x0))]);
const modelOf = (b, p) => TOWN.plan(b).model[pid(...p)];
expect(modelOf(sqBoard([[3, 4], [4, 4], [5, 4]]), [4, 4]) === 'rows', 'a 1-wide line is a row');
expect(modelOf(sqBoard(block(3, 5, 4, 6)), [3, 4]) === 'strip' && modelOf(sqBoard(block(3, 6, 4, 6)), [3, 4]) === 'strip', 'a 2-wide block is a strip');
expect(modelOf(sqBoard(block(3, 6, 3, 6)), [3, 4]) === 'terrace', 'a 3 × 3 block is a terrace');
expect(modelOf(sqBoard([...block(3, 6, 4, 6), [3, 6]]), [3, 4]) === 'terrace', 'a 2-wide block with a 1-wide part is a terrace');
const cellId = (i, j) => j * 9 + i;
const slotsIn = (b, cell) => TOWN.build(b).quarters.filter((q) => q.cell === cellId(...cell)).map((q) => q.slot);
const rowBoard = sqBoard([[3, 4], [4, 4], [5, 4]]);
expect(slotsIn(rowBoard, [4, 4]).filter((s) => s === 'slope').length === 2 && slotsIn(rowBoard, [5, 4]).includes('gable'), 'a row has slopes along it and a gable at its end');
const lBoard = sqBoard([[4, 4], [5, 4], [6, 4], [4, 5], [4, 6]]);
expect(slotsIn(lBoard, [4, 4]).includes('valley') && slotsIn(lBoard, [3, 3]).includes('hip'), 'an L has a valley inside and a hip outside');
for (let mask = 0; mask < 16; mask++) {
  const corners = [[4, 4], [5, 4], [5, 5], [4, 5]].filter((_, k) => mask & (1 << k));
  const t = TOWN.build(sqBoard(corners));
  const mixed = [0, 1, 2, 3].filter((k) => ((mask >> k) & 1) !== ((mask >> ((k + 1) % 4)) & 1)).length;
  expect(t.walls.filter((w) => w.cell === cellId(4, 4)).length === mixed && t.quarters.filter((q) => q.cell === cellId(4, 4)).length === corners.length, `corner mask ${mask}: ${mixed} wall halves and one quarter for each filled corner`);
}
const stripRoof = TOWN.build(sqBoard(block(3, 6, 4, 6)));
expect(stripRoof.quarters.filter((q) => q.cell === cellId(3, 4)).every((q) => q.heights[0] === 1 && q.heights[2] === 2), 'a strip: the points are 1 level up and the ridge passes the full cell centers at 2');
const gableWall = stripRoof.walls.find((w) => w.cell === cellId(5, 4));
expect(gableWall && Math.max(...gableWall.levels) === 2 && Math.min(...gableWall.levels) === 1, 'a strip: the end wall rises to the ridge');
expect(stripRoof.walls.filter((w) => w.cell === cellId(4, 3)).every((w) => w.levels[0] === 0 && w.levels[1] === 0), 'a strip: the side walls stay at the eave');
const two = sqBoard([[3, 4], [4, 4]]);
[[5, 4], [6, 4]].forEach(([i, j]) => two.set(pid(i, j), 1));
const partyTown = TOWN.build(two);
expect(partyTown.parties.length === 2 && partyTown.parties.every((p) => p.owners[0] !== p.owners[1]), 'two joined rows have one party wall (2 halves) between them');

const towns = [['test board', TOWN.test()], ...[1, 2, 3, 4].map((s) => [`demo ${s}`, TOWN.demo(s)])];
const townProblems = new Set();
const models = new Set();
for (const [name, board] of towns) {
  const t = TOWN.build(board);
  t.plan.buildings.forEach((b) => models.add(b.model));
  if (!t.faces.every((f) => f.halves.length === 2)) townProblems.add(`${name}: every outside face has 2 wall halves`);
  const partyKeys = t.parties.map((p) => `${p.cell}|${p.edge}`);
  if (new Set(partyKeys).size !== partyKeys.length) townProblems.add(`${name}: each party-wall half occurs once`);
  const heightAt = new Map();
  for (const q of t.quarters) {
    q.ids.forEach((id, i) => {
      const key = `${q.owner}|${id}`;
      if (heightAt.has(key) && heightAt.get(key) !== q.heights[i]) townProblems.add(`${name}: roof heights agree where quarters meet`);
      heightAt.set(key, q.heights[i]);
    });
  }
  if (!t.walls.every((w) => w.levels.every(Number.isFinite) && w.n.every(Number.isFinite))) townProblems.add(`${name}: finite walls`);
  if (!t.joints.every((j) => j.halves.length <= 2)) townProblems.add(`${name}: at most 2 halves at a joint`);
  const doors = t.plan.buildings.map(() => ({ width: 0.8, height: 1.5, hinges: false }));
  for (const u of [1.3, 2.0, 2.6]) {
    const props = TOWN.props(t, { unit: u, seed: 3, windowChance: 0.7, doors });
    for (const b of t.plan.buildings) {
      const own = props.filter((p) => p.owner === b.id && p.kind === 'door');
      const room = t.faces.filter((f) => f.owner === b.id).some((f) => 2 * (f.half * u - 0.22) >= 0.8 + 0.4);
      if (own.length !== (room ? 1 : 0)) townProblems.add(`${name}, unit ${u}: one door for each building with a wide enough face`);
    }
    if (!props.every((p) => p.width + 2 * (p.kind === 'door' ? 0.2 : 0.09) <= 2 * (p.face.half * u - 0.22) + 1e-9)) townProblems.add(`${name}, unit ${u}: no prop is wider than its face`);
    const ids = props.map((p) => `${p.owner}|${p.face.id}`);
    if (new Set(ids).size !== ids.length) townProblems.add(`${name}, unit ${u}: one prop at most on each face`);
  }
}
expect(townProblems.size === 0, `town boards: ${townProblems.size ? [...townProblems].join('; ') + ' FAILED' : 'all good'}`);
const placeProblems = new Set();
for (const [name, board] of towns) {
  const t = TOWN.build(board);
  const doors = t.plan.buildings.map(() => ({ width: 0.8, height: 1.5, hinges: false }));
  for (const u of [2.0, 2.6]) {
    const props = TOWN.props(t, { unit: u, seed: 5, windowChance: 0.9, doors, maxWindows: 2, clear: 0.38, doorClear: 0.15, gap: 0.3, frame: 0.26, trim: 0.12 });
    for (const f of t.faces) {
      const own = props.filter((p) => p.face === f);
      if (!own.length) continue;
      const width = 2 * f.half * u;
      const frame = (kind) => (kind === 'door' ? 0.26 : 0.12);
      const clear = own.some((o) => o.kind === 'door') ? 0.15 : 0.38;
      const xs = TOWN.placeOpenings(own, width, { clear, gap: 0.3, frame });
      const spans = own.map((o, k) => [xs[k] - o.width / 2 - frame(o.kind), xs[k] + o.width / 2 + frame(o.kind)]);
      if (!spans.every(([a, b]) => a >= -width / 2 + clear - 1e-6 && b <= width / 2 - clear + 1e-6)) placeProblems.add(`${name}, unit ${u}: every opening stays inside its wall piece`);
      if (spans.some((s, k) => k > 0 && s[0] < spans[k - 1][1] + 0.3 - 1e-6)) placeProblems.add(`${name}, unit ${u}: openings in one piece are 30 cm apart`);
    }
  }
}
expect(placeProblems.size === 0, `whole wall pieces: ${placeProblems.size ? [...placeProblems].join('; ') + ' FAILED' : 'every opening fits in its piece, with the gap'}`);
expect(models.has('rows') && models.has('strip'), `town boards have rows and strips (${[...models].join(', ')})`);
{
  const same = (t, u) => ['walls', 'parties', 'quarters', 'faces', 'joints', 'ridges'].every((k) => JSON.stringify(t[k]) === JSON.stringify(u[k]));
  const problems = new Set();
  const d = 0.1;
  const midOf = (w) => [(w.a[0] + w.b[0]) / 2, (w.a[1] + w.b[1]) / 2];
  for (const [name, board] of [...towns, ['unit scene', TOWN.units()]]) {
    const t = TOWN.build(board);
    if (!same(t, TOWN.inset(t, { inset: 0, turn: 0 }))) problems.add(`${name}: inset 0 and turn 0 change nothing`);
    const u = TOWN.inset(t, { inset: d });
    const shift = u.walls.map((w, i) => ((midOf(w)[0] - midOf(t.walls[i])[0]) * w.n[0] + (midOf(w)[1] - midOf(t.walls[i])[1]) * w.n[1]));
    if (!shift.every((x) => x <= -d / 2 + 1e-9) || shift.filter((x) => Math.abs(x + d) < 1e-9).length < 0.9 * shift.length) problems.add(`${name}: every outside wall half moves in`);
    if (!u.parties.every((p, i) => {
      const o = t.parties[i];
      const v = [p.b[0] - o.a[0], p.b[1] - o.a[1]];
      const dir = [o.b[0] - o.a[0], o.b[1] - o.a[1]];
      return p.a[0] === o.a[0] && p.a[1] === o.a[1] && Math.abs(v[0] * dir[1] - v[1] * dir[0]) < 1e-9;
    })) problems.add(`${name}: party walls stay on their line`);
    const turned = TOWN.inset(t, { inset: d, turn: 0.2, seed: 3, margin: 0.05 });
    const joined = new Set(t.parties.flatMap((p) => p.owners));
    if (turned.turns.some((a, b) => a !== 0 && joined.has(b))) problems.add(`${name}: buildings with a party wall do not turn`);
    for (const b of t.plan.buildings) {
      const own = turned.walls.filter((w) => w.owner === b.id).flatMap((w) => [w.a, w.b]);
      const sq = b.points.map((p) => board.grid.points[p]);
      if (!own.every((v) => sq.some(([x, z]) => Math.abs(v[0] - x) <= 0.5 - 0.05 + 1e-9 && Math.abs(v[1] - z) <= 0.5 - 0.05 + 1e-9) || sq.length > 1)) problems.add(`${name}: the walls of a 1 × 1 house stay inside its cell`);
    }
    if (name === 'unit scene' && turned.turns.filter((a) => a !== 0).length < 5) problems.add(`${name}: most houses turn`);
  }
  expect(problems.size === 0, `inset and turn: ${problems.size ? [...problems].join('; ') + ' FAILED' : 'no change at 0, outside walls move in, party walls keep their line, joined buildings stay straight, 1 × 1 houses stay in their cells'}`);
}
const farm = sqBoard([[3, 3], [4, 3], [3, 4], [4, 4]], TOWN.FIELD);
[[6, 3], [6, 4]].forEach(([i, j]) => farm.set(pid(i, j), TOWN.BARN));
const farmTown = TOWN.build(farm);
expect(TOWN.fields(farm).length === 1 && TOWN.fields(farm)[0].points.length === 4 && farmTown.plan.buildings.length === 1 && TOWN.kindOf(farmTown.plan.buildings[0].key) === TOWN.BARN,
  'a wheat field is one field and no building; the barn next to it is the only building');
const demoFields = [1, 2, 3].map((s) => TOWN.fields(TOWN.demo(s)));
expect(demoFields.every((f) => f.length >= 1 && f.every((x) => x.points.length >= 2)), `the square demos have wheat fields (${demoFields.map((f) => f.length).join(', ')})`);

const pathBoard = sqBoard([[3, 3], [4, 3], [4, 4], [7, 7]], TOWN.PATH);
const pathNet = TOWN.paths(pathBoard);
expect(pathNet.points.length === 4 && pathNet.edges.length === 2 && TOWN.build(pathBoard).plan.buildings.length === 0, 'path points join along grid edges and are not buildings');
const doorBoard = sqBoard([[4, 4]], 0);
doorBoard.set(pid(4, 6), TOWN.PATH);
const doorTown = TOWN.build(doorBoard);
const doorProps = TOWN.props(doorTown, { unit: 2.8, seed: 1, windowChance: 0, doors: [{ width: 0.7, height: 1.1 }], prefer: (f) => f.q === pid(4, 5) });
expect(doorProps.length === 1 && doorProps[0].face.q === pid(4, 5), 'the door goes on the preferred face');
const unitPaths = TOWN.paths(TOWN.units());
expect(unitPaths.points.length === 48 && unitPaths.edges.length === 48, `the unit scene has a '#' of paths (${unitPaths.points.length} points, ${unitPaths.edges.length} edges)`);
const treeBoard = sqBoard([[2, 2], [3, 2]], TOWN.PINE);
treeBoard.set(pid(6, 6), 3 * 16 + TOWN.BLOCKY);
const treeList = TOWN.trees(treeBoard);
expect(treeList.length === 3 && treeList.filter((t) => t.kind === TOWN.BLOCKY).length === 1 && TOWN.build(treeBoard).plan.buildings.length === 0 && TOWN.family(3 * 16 + TOWN.BLOCKY) === 3,
  'tree points (kind in the low 4 bits) are trees and not buildings, and keep their family');
{
  const opts = { count: 20, seed: 10, clear: 0.39, gap: 0.63, reach: 2 };
  const peopleProblems = new Set();
  for (const [name, board] of [['unit scene', TOWN.units()], ['demo 4', TOWN.demo(4)], ['demo 2', TOWN.demo(2)]]) {
    const spots = TOWN.people(board, opts);
    if (JSON.stringify(spots) !== JSON.stringify(TOWN.people(board, opts))) peopleProblems.add(`${name}: the same seed gives the same spots`);
    if (spots.length !== opts.count) peopleProblems.add(`${name}: all ${opts.count} meeples find room (${spots.length})`);
    const g = board.grid;
    const far = (q, at) => Math.max(Math.abs(q[0] - at[0]), Math.abs(q[1] - at[1]));
    for (const s of spots) {
      if (g.points.some((q, p) => board.key(p) !== null && !TOWN.isPath(board.key(p)) && far(q, s.at) < 0.5 + opts.clear)) peopleProblems.add(`${name}: clear of buildings, fields, and trees`);
      if (!g.points.some((q, p) => board.key(p) !== null && !TOWN.isField(board.key(p)) && !TOWN.isTree(board.key(p)) && far(q, s.at) <= opts.reach)) peopleProblems.add(`${name}: near a building or path`);
      if (spots.some((o) => o !== s && Math.hypot(o.at[0] - s.at[0], o.at[1] - s.at[1]) < opts.gap)) peopleProblems.add(`${name}: apart`);
      if (!(s.family >= 0 && s.family < 8)) peopleProblems.add(`${name}: a family color`);
    }
  }
  expect(peopleProblems.size === 0, `town meeples: ${peopleProblems.size ? [...peopleProblems].join('; ') + ' FAILED' : 'the same for a seed, all find room, clear of buildings, fields, and trees, in the town, apart'}`);
}
{
  const problems = [];
  const board = sqBoard([[4, 4]], TOWN.SAWMILL);
  board.set(pid(5, 4), TOWN.PATH);
  board.set(pid(4, 6), 2 * 16 + 1);
  const [site] = TOWN.industries(board);
  const t = TOWN.build(board);
  if (TOWN.industries(board).length !== 1 || t.plan.buildings.length !== 1 || TOWN.trees(board).length !== 0) problems.push('an industry point is an industry, not a building of the town kit or a tree');
  if (site.front !== pid(5, 4)) problems.push('the front faces the path point');
  if (site.props.length !== TOWN.INDUSTRY_PROPS[TOWN.SAWMILL] || site.props.some((q) => q === site.front || board.key(q) !== null)) problems.push('the props go on free points other than the front');
  const busy = new Set(site.props);
  const doorQ = (avoid) => TOWN.props(t, { unit: 2.8, seed: 1, windowChance: 0, doors: [{ width: 0.7, height: 1.1 }], prefer: (f) => f.q === pid(4, 5), avoid }).find((p) => p.kind === 'door').face.q;
  if (doorQ(null) !== pid(4, 5) || busy.has(doorQ((f) => busy.has(f.q)))) problems.push('with avoid, a house door keeps off the prop points of an industry');
  const units = TOWN.units();
  const sites = TOWN.industries(units);
  if (sites.map((s) => s.kind).sort((a, b) => a - b).join() !== [TOWN.LUMBER, TOWN.SAWMILL, TOWN.SHOP, TOWN.MILL, TOWN.BAKERY].join()) problems.push('the unit scene has one of each industry');
  if (!sites.every((s) => TOWN.isPath(units.key(s.front)) && s.props.length === TOWN.INDUSTRY_PROPS[s.kind])) problems.push('in the unit scene each industry faces a path and has all its props');
  const g = units.grid;
  const trees = TOWN.trees(units).map((x) => x.p);
  if (trees.some((p) => g.neighbors[p].some((q) => TOWN.isIndustry(units.key(q))))) problems.push('no tree next to an industry');
  const camp = sites.find((s) => s.kind === TOWN.LUMBER).p;
  if (!trees.some((p) => Math.hypot(g.points[p][0] - g.points[camp][0], g.points[p][1] - g.points[camp][1]) <= 2)) problems.push('a grove next to the lumber camp');
  const ut = TOWN.build(units);
  const unitBusy = new Set(sites.flatMap((s) => s.props));
  const unitDoors = TOWN.props(ut, { unit: 2.8, seed: 1, windowChance: 0, doors: ut.plan.buildings.map(() => ({ width: 0.7, height: 1.1 })), avoid: (f) => unitBusy.has(f.q) }).filter((p) => p.kind === 'door');
  if (unitDoors.length !== ut.plan.buildings.length || unitDoors.some((d) => unitBusy.has(d.face.q))) problems.push('in the unit scene every building has a door, and none faces an industry prop');
  expect(problems.length === 0, `industries: ${problems.length ? problems.join('; ') + ' FAILED' : 'not buildings or trees, the front on a path, props on free points, house doors off the props, and the unit scene has all 5, each on a path, with a grove by the lumber camp'}`);
}
require('./blob.js');
{
  const blob = globalThis.BLOB.mesh([{ x: 0, y: 0, z: 0, hx: 0.5, hy: 0.3, hz: 0.4, yaw: 0.3, r: 0.08 }, { x: 0.1, y: 0.45, z: 0, hx: 0.35, hy: 0.25, hz: 0.3, yaw: -0.2, r: 0.06 }], { k: 0.25, cell: 0.04 });
  const edgeUse = new Map();
  for (let t = 0; t < blob.indices.length; t += 3) {
    for (let e = 0; e < 3; e++) {
      const [a, b] = [blob.indices[t + e], blob.indices[t + (e + 1) % 3]];
      const key = a < b ? a + ',' + b : b + ',' + a;
      edgeUse.set(key, (edgeUse.get(key) || 0) + 1);
    }
  }
  let worst = 0;
  for (let p = 0; p < blob.positions.length; p += 3) worst = Math.max(worst, Math.abs(blob.distance(blob.positions[p], blob.positions[p + 1], blob.positions[p + 2])));
  const sharp = globalThis.BLOB.distance([{ x: 0, y: 0, z: 0, hx: 0.5, hy: 0.3, hz: 0.4, yaw: 0.3, r: 0.08 }, { x: 0.1, y: 0.45, z: 0, hx: 0.35, hy: 0.25, hz: 0.3, yaw: -0.2, r: 0.06 }], 0);
  const merged = globalThis.BLOB.distance([{ x: 0, y: 0, z: 0, hx: 0.5, hy: 0.3, hz: 0.4, yaw: 0.3, r: 0.08 }, { x: 0.1, y: 0.45, z: 0, hx: 0.35, hy: 0.25, hz: 0.3, yaw: -0.2, r: 0.06 }], 0.25);
  expect(blob.indices.length > 300 && [...edgeUse.values()].every((n) => n === 2) && worst < 0.02 && merged(0.5, 0.33, 0) < 0 && sharp(0.5, 0.33, 0) > 0,
    `merged blocks (blob.js): a closed mesh (${blob.indices.length / 3} triangles), vertices on the surface (within ${worst.toFixed(3)} m), and the inside corner filled`);
}
require('./meeple.js');
{
  const H = 1.6;
  const problems = [];
  for (const edge of [0, 0.04]) {
    const name = edge ? 'rounded edges' : 'sharp edges';
    const m = globalThis.MEEPLE.mesh({ height: H, cell: 0.02, edge });
    const pkey = (i) => [0, 1, 2].map((k) => Math.round(m.positions[3 * i + k] * 1e5)).join(',');
    const edgeUse = new Map();
    for (let t = 0; t < m.indices.length; t += 3) {
      for (let e = 0; e < 3; e++) {
        const key = pkey(m.indices[t + e]) + '>' + pkey(m.indices[t + (e + 1) % 3]);
        edgeUse.set(key, (edgeUse.get(key) || 0) + 1);
      }
    }
    const closed = [...edgeUse.keys()].every((k) => {
      const [a, b] = k.split('>');
      return edgeUse.get(k) === 1 && edgeUse.get(b + '>' + a) === 1;
    });
    if (!closed) problems.push(`${name}: closed mesh, every edge used once in each direction`);
    const range = [0, 1, 2].map((a) => {
      let [lo, hi] = [Infinity, -Infinity];
      for (let i = a; i < m.positions.length; i += 3) [lo, hi] = [Math.min(lo, m.positions[i]), Math.max(hi, m.positions[i])];
      return [lo, hi];
    });
    if (Math.abs(range[1][0]) > 0.01 || Math.abs(range[1][1] - H) > 0.01) problems.push(`${name}: feet on the ground and ${H} m tall`);
    if (Math.abs(range[0][0] + H / 2) > 0.01 || Math.abs(range[0][1] - H / 2) > 0.01) problems.push(`${name}: as wide as it is tall, the same on the left and the right`);
    if (Math.abs(range[2][1] - range[2][0] - globalThis.MEEPLE.DEPTH * H) > 0.01) problems.push(`${name}: the depth is the extrusion depth`);
    let outward = 0;
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, b, c] = [0, 1, 2].map((k) => [0, 1, 2].map((j) => m.positions[3 * m.indices[t + k] + j]));
      const u = [0, 1, 2].map((j) => b[j] - a[j]), w = [0, 1, 2].map((j) => c[j] - a[j]);
      const n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
      outward += [0, 1, 2].reduce((s, j) => s + n[j] * m.normals[3 * m.indices[t] + j], 0) > 0 ? 1 : 0;
    }
    if (outward !== m.indices.length / 3) problems.push(`${name}: every triangle faces along its normals`);
    const sd = globalThis.MEEPLE.distance(H, edge);
    const at = (x, y) => sd(x * H, y * H, 0);
    if (!(at(0, 0.45) < 0 && at(0, 0.85) < 0 && at(0.45, 0.58) < 0 && at(-0.45, 0.58) < 0)) problems.push(`${name}: body, head, and both arms are solid`);
    if (!(at(0, 0.1) > 0 && at(0.3, 0.85) > 0 && at(0.45, 0.4) > 0)) problems.push(`${name}: a gap between the legs, and air beside the head and under the arms`);
  }
  expect(problems.length === 0, `meeple: ${problems.length ? problems.join('; ') + ' FAILED' : 'sharp and rounded: closed meshes facing out, on the ground, as wide as tall, the extrusion depth, solid where they should be'}`);
}
require('./walk.js');
{
  const W = globalThis.WALK;
  const problems = [];
  const g = W.makeGrid({ x0: 0, z0: 0, x1: 10, z1: 10, cell: 0.25 });
  W.block(g, [4.5, 0, 5.5, 8]);
  const p = W.findPath(g, [1, 2], [9, 2]);
  const onFree = (pts) => pts.slice(1, -1).every((q) => W.free(g, ...W.cellOf(g, q)));
  if (!p || !onFree(p) || !p.some((q) => q[1] > 8)) problems.push('the route goes around a wall, on free cells only');
  if (!p || p[0][0] !== 1 || p[p.length - 1][0] !== 9) problems.push('the route starts and ends at the asked points');
  const closed = W.makeGrid({ x0: 0, z0: 0, x1: 10, z1: 10, cell: 0.25 });
  W.block(closed, [4.5, 0, 5.5, 10]);
  if (W.findPath(closed, [1, 2], [9, 2]) !== null) problems.push('no route through a wall that closes the grid');
  const lane = W.makeGrid({ x0: 0, z0: 0, x1: 10, z1: 10, cell: 0.25 });
  W.cheapen(lane, [1, 2], [1, 8], 0.4, 0.2);
  W.cheapen(lane, [1, 8], [9, 8], 0.4, 0.2);
  W.cheapen(lane, [9, 8], [9, 2], 0.4, 0.2);
  const viaLane = W.findPath(lane, [1, 2], [9, 2]);
  if (!viaLane || !viaLane.some((q) => q[1] > 7.5)) problems.push('a cheap path is taken when it costs less than the straight line over grass');
  const sm = W.smooth(p || [[0, 0], [1, 0]]);
  const rt = W.route(sm);
  const end = rt.at(rt.length).p;
  if (sm[0] !== (p || [[0, 0]])[0] || Math.hypot(end[0] - sm[sm.length - 1][0], end[1] - sm[sm.length - 1][1]) > 1e-9 || Math.abs(Math.hypot(...rt.at(rt.length / 2).dir) - 1) > 1e-9) problems.push('the smooth line keeps its ends, and the route gives points and unit directions');
  const U = 2.8;
  const board = TOWN.units();
  const t = TOWN.build(board);
  const [bxs, bzs] = [board.grid.points.map((q) => q[0]), board.grid.points.map((q) => q[1])];
  const town = W.makeGrid({ x0: (Math.min(...bxs) - 1) * U, z0: (Math.min(...bzs) - 1) * U, x1: (Math.max(...bxs) + 1) * U, z1: (Math.max(...bzs) + 1) * U, cell: 0.3 });
  board.grid.points.forEach((q, i) => {
    const k = board.key(i);
    if (k !== null && !TOWN.isPath(k)) W.block(town, [(q[0] - 0.5) * U, (q[1] - 0.5) * U, (q[0] + 0.5) * U, (q[1] + 0.5) * U], 0.2);
  });
  require('./paths.js');
  const blocked = board.grid.points.filter((_, i) => board.key(i) !== null && !TOWN.isPath(board.key(i))).map((q) => [q[0] * U, q[1] * U]);
  const lines = globalThis.PATHS.curvedLines(board.grid, TOWN.paths(board), U, { r: 0.55, bend: 0.6, scale: 9, mid: 0.4, seed: 1, blocked, keep: 0.33 }).lines;
  for (const l of lines) W.cheapen(town, l.a, l.b, l.r, 0.35);
  const fronts = t.plan.buildings.map((b) => t.faces.find((f) => f.owner === b.id)).map((f) => [(f.at[0] + (f.n[0] * 0.8) / U) * U, (f.at[1] + (f.n[1] * 0.8) / U) * U]);
  let found = 0;
  let onPath = 0;
  let cells = 0;
  for (let i = 0; i < fronts.length; i++) {
    const route = W.findPath(town, fronts[i], fronts[(i + 4) % fronts.length]);
    if (!route) continue;
    found++;
    if (!route.slice(1, -1).every((q) => W.free(town, ...W.cellOf(town, q)))) problems.push('town routes stay on free cells');
    for (const q of route.slice(1, -1)) {
      cells++;
      const [ci, cj] = W.cellOf(town, q);
      if (town.cost[cj * town.nx + ci] < 1) onPath++;
    }
  }
  if (found !== fronts.length) problems.push(`every house front reaches another in the unit scene (${found} of ${fronts.length})`);
  if (onPath / Math.max(1, cells) < 0.6) problems.push(`town routes keep to the paths (${((100 * onPath) / Math.max(1, cells)).toFixed(0)} % of cells)`);
  expect(problems.length === 0, `walking: ${problems.length ? problems.join('; ') + ' FAILED' : `around walls, not through closed walls, along cheap paths, smooth lines; unit scene: every house reaches another, ${((100 * onPath) / Math.max(1, cells)).toFixed(0)} % of route cells on paths`}`);
}
require('./woodpalette.js');
{
  const W = globalThis.WOODPALETTE;
  const problems = [];
  if (!['#6b6259', '#a9825d', '#664231', '#000000', '#ffffff'].every((h) => W.oklabToHex(W.hexToOklab(h)) === h)) problems.push('hex to OKLab and back gives the same color');
  const p = { fresh: '#b09a76', weathered: '#5c564f', gray: 0, end: 0, shingle: 0.45, plank: 0.6, frame: 1, barkDark: 0.85, barkChroma: 1.6, barkHue: -14, darkL: 0.7 };
  const r = W.ramp(p);
  if (r.end !== p.fresh || r.frame !== p.weathered) problems.push('the ramp ends are the fresh and weathered colors');
  const L = (h) => W.hexToOklab(h)[0];
  if (!['end', 'shingle', 'plank', 'frame', 'bark', 'dark'].every((k, i, all) => i === 0 || L(r[all[i - 1]]) > L(r[k]))) problems.push('lightness goes down from end grain to shingles, planks, frame, bark, and dark');
  const shop = W.ramp({ ...p, end: 0.29, gray: 0.1, sawn: 0, furniture: 0.15 });
  if (!(L(shop.sawn) > L(shop.furniture) && L(shop.furniture) > L(shop.end) && shop.sawn !== p.fresh)) problems.push('sawn boards are the lightest, furniture between them and end grain, and grayness applies to them');
  const grayRamp = W.ramp({ ...p, gray: 1 });
  const spread = (h) => Math.max(...[1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16))) - Math.min(...[1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)));
  if (!W.ROLES.every((k) => spread(grayRamp[k]) <= 2)) problems.push('grayness 1 gives gray colors');
  if (!W.ROLES.every((k) => /^#[0-9a-f]{6}$/.test(r[k]))) problems.push('every role is a hex color');
  expect(problems.length === 0, `wood palette: ${problems.length ? problems.join('; ') + ' FAILED' : 'OKLab round trip, ramp ends, lightness order, grayness, hex colors'}`);
}
require('./paths.js');
const { PATHS } = globalThis;
const pathBounds = { x0: -2, z0: -2, x1: 6, z1: 6 };
const fieldAt = (f, x, z) => {
  const sx = (f.bounds.x1 - f.bounds.x0) / f.nx;
  const sz = (f.bounds.z1 - f.bounds.z0) / f.nz;
  return f.data[Math.floor((z - f.bounds.z0) / sz) * f.nx + Math.floor((x - f.bounds.x0) / sx)];
};
const straight = PATHS.bake([{ a: [0, 0], b: [2, 0], r: 0.5 }, { a: [2, 0], b: [4, 0], r: 0.5 }], pathBounds, 0.05, { round: 0.3 });
expect(Math.abs(fieldAt(straight, 2.01, 0.51)) < 0.04 && Math.abs(fieldAt(straight, 2.01, 0.51) - fieldAt(straight, 1.01, 0.51)) < 1e-4 && fieldAt(straight, 2.01, 0.01) < -0.2,
  'a straight path keeps its width where 2 pieces meet (no bulge)');
const corner = PATHS.bake([{ a: [0, 0], b: [2, 0], r: 0.5 }, { a: [2, 0], b: [2, 2], r: 0.5 }], pathBounds, 0.05, { round: 0.3 });
const sharp = PATHS.bake([{ a: [0, 0], b: [2, 0], r: 0.5 }, { a: [2, 0], b: [2, 2], r: 0.5 }], pathBounds, 0.05);
expect(fieldAt(corner, 1.46, 0.56) < -0.03 && fieldAt(sharp, 1.46, 0.56) > 0, 'corner rounding fills the inside corner');
const branch = PATHS.doorLines([{ at: [1, 1.5] }, { at: [1, 5] }], [{ a: [0, 0], b: [4, 0], r: 0.5 }], { reach: 2, r: 0.3 });
expect(branch.length === 1 && Math.abs(branch[0].b[0] - 1) < 1e-9 && Math.abs(branch[0].b[1]) < 1e-9, 'a door branch goes to the nearest point of a path in reach, and only in reach');
{
  const rect = { at: [2, 2], half: [1, 0.5], yaw: Math.PI / 2 };
  const yard = PATHS.bake([{ rect, r: 0.2 }], pathBounds, 0.05);
  const joined = PATHS.bake([{ rect, r: 0.2 }, { a: [2, 2.9], b: [2, 5], r: 0.3 }], pathBounds, 0.05, { round: 0.3 });
  const d = (x, z) => PATHS.rectDistance([x, z], rect, 0.2);
  expect(Math.abs(d(2, 3)) < 1e-9 && Math.abs(d(2.5, 2)) < 1e-9 && d(2.9, 2) > 0.3 && Math.abs(d(2.5, 3) - (Math.SQRT2 - 1) * 0.2) < 1e-9
    && fieldAt(yard, 2.01, 2.01) < -0.4 && fieldAt(yard, 2.01, 3.4) > 0.3 && fieldAt(joined, 2.01, 3.01) < -0.1,
    'a dirt yard: a turned rectangle with rounded corners, dirt inside, grass outside, one dirt area with a path that touches it');
}
{
  const U = 2.8;
  const board = TOWN.units();
  const g = board.grid;
  const net = TOWN.paths(board);
  const blocked = g.points.filter((_, p) => board.key(p) !== null && !TOWN.isPath(board.key(p))).map((q) => [q[0] * U, q[1] * U]);
  const opts = { r: 0.55, bend: 0.6, scale: 9, mid: 0.4, seed: 1, blocked, keep: 0.33 };
  const curved = PATHS.curvedLines(g, net, U, opts);
  const problems = [];
  if (JSON.stringify(curved.lines) !== JSON.stringify(PATHS.curvedLines(g, net, U, opts).lines)) problems.push('the same seed gives the same lines');
  const moves = net.points.map((p) => Math.hypot(curved.moved.get(p)[0] - g.points[p][0] * U, curved.moved.get(p)[1] - g.points[p][1] * U));
  if (Math.max(...moves) > opts.bend * Math.SQRT2 + 1e-9 || Math.max(...moves) < 0.1) problems.push(`the points move off the grid, by at most the bend (${Math.max(...moves).toFixed(2)} m)`);
  const key = (x) => x.map((v) => v.toFixed(6)).join(',');
  const parent = new Map();
  const find = (k) => (parent.get(k) === k ? k : find(parent.get(k)));
  for (const l of curved.lines) for (const k of [key(l.a), key(l.b)]) if (!parent.has(k)) parent.set(k, k);
  for (const l of curved.lines) parent.set(find(key(l.a)), find(key(l.b)));
  if (new Set([...parent.keys()].map(find)).size !== 1 || !net.points.every((p) => parent.has(key(curved.moved.get(p))))) problems.push('one connected network through every moved point');
  const clear = (x) => Math.min(...blocked.map((b) => Math.max(Math.abs(x[0] - b[0]), Math.abs(x[1] - b[1])) - U / 2 - opts.r));
  const worst = Math.min(...curved.lines.flatMap((l) => [l.a, l.b]).map(clear));
  if (worst < opts.keep - 0.05) problems.push(`the path edge stays clear of buildings and trees (${worst.toFixed(2)} m)`);
  const flat = PATHS.curvedLines(g, net, U, { ...opts, bend: 0, mid: 0 }).lines;
  const onGrid = (v) => Math.abs(v / U - Math.round(v / U)) < 1e-9;
  if (!flat.every((l) => [l.a, l.b].every((x) => onGrid(x[0]) || onGrid(x[1])))) problems.push('with no bend, the paths stay on the grid lines');
  const door = { at: [3 * U, 3.5 * U], n: [0, 1] };
  const twig = PATHS.doorLines([door], curved.lines, { reach: 1.8 * U, r: 0.35, out: 1 });
  const end = twig[twig.length - 1].b;
  const onPath = Math.min(...curved.lines.map((l) => PATHS.nearestOnSegment(end, l.a, l.b).d));
  const first = [twig[0].b[0] - twig[0].a[0], twig[0].b[1] - twig[0].a[1]];
  if (key(twig[0].a) !== key(door.at) || onPath > 1e-6 || first[1] / Math.hypot(...first) < 0.7) problems.push('a curved door branch starts at the door, leaves it straight out, and ends on the path');
  expect(problems.length === 0, `curved paths: ${problems.length ? problems.join('; ') + ' FAILED' : 'the same for a seed, off the grid, connected, clear of buildings, on the grid with no bend, door branches from the door to the path'}`);
}

require('./clutter.js');
const { CLUTTER } = globalThis;
const corners = (p) => [-1, 1].flatMap((a) => [-1, 1].flatMap((b) => [-1, 1].map((c) => [0, 1, 2].map((k) => p.center[k] + (a * p.x[k] * p.size[0] + b * p.y[k] * p.size[1] + c * p.z[k] * p.size[2]) / 2))));
const boxOf = (p) => [0, 1, 2].map((k) => [Math.min(...corners(p).map((q) => q[k])), Math.max(...corners(p).map((q) => q[k]))]);
const crateProblems = new Set();
for (const [type, size] of Object.entries(CLUTTER.CRATES)) {
  const parts = CLUTTER.crateParts({ size, flip: true });
  const name = `${type} crate`;
  if (!parts.every((p) => corners(p).every((q) => q.every((v, k) => Math.abs(v) <= size[k] / 2 + 1e-9)))) crateProblems.add(`${name}: every part is inside the crate`);
  const square = parts.filter((p) => p.kind !== 'brace').map(boxOf);
  for (let i = 0; i < square.length; i++) {
    for (let j = i + 1; j < square.length; j++) {
      const volume = [0, 1, 2].reduce((v, k) => v * Math.max(0, Math.min(square[i][k][1], square[j][k][1]) - Math.max(square[i][k][0], square[j][k][0])), 1);
      if (volume > 1e-9) crateProblems.add(`${name}: no panels or battens overlap`);
    }
  }
  const shellVolume = parts.filter((p) => p.kind !== 'brace').reduce((v, p) => v + p.size[0] * p.size[1] * p.size[2], 0);
  const t = CLUTTER.BATTEN.depth;
  const inner = size.map((s) => s - 2 * t - 2 * CLUTTER.PANEL).reduce((a, b) => a * b, 1);
  const frameHoles = CLUTTER.shell(...size, t).reduce((v, f) => v + (f.uSize - 2 * CLUTTER.BATTEN.width) * (f.vSize - 2 * CLUTTER.BATTEN.width) * t, 0);
  if (Math.abs(shellVolume + inner + frameHoles - size.reduce((a, b) => a * b, 1)) > 1e-9) crateProblems.add(`${name}: the panels and battens close the crate with no gap`);
  if (!parts.filter((p) => p.kind === 'panel').every((p) => Math.abs(p.size[0] / p.board - Math.round(p.size[0] / p.board)) < 1e-9)) crateProblems.add(`${name}: a whole number of boards fits each panel`);
  if (parts.filter((p) => p.kind === 'brace').length !== 4) crateProblems.add(`${name}: a brace on each side face`);
}
expect(crateProblems.size === 0, `crates: ${crateProblems.size ? [...crateProblems].join('; ') + ' FAILED' : 'all parts inside, no overlaps, closed, whole boards, 4 braces'}`);
const BR = CLUTTER.BARREL;
expect(Math.abs(CLUTTER.barrelRadius(BR.height / 2) - BR.end) < 1e-9 && Math.abs(CLUTTER.barrelRadius(-BR.height / 2) - BR.end) < 1e-9 && Math.abs(CLUTTER.barrelRadius(0) - BR.belly) < 1e-9,
  'barrel: the end radius at the ends and the belly radius in the middle');
{
  const hoops = CLUTTER.barrelHoops();
  const headBottom = BR.height / 2 - BR.headInset - BR.headThick;
  expect(hoops.every((h, i) => h.y0 < h.y1 && (i === 0 || hoops[i - 1].y1 < h.y0)) && hoops[0].y0 >= -headBottom - 1e-9 && hoops[hoops.length - 1].y1 <= headBottom + 1e-9
    && hoops.every((h) => h.r0 > CLUTTER.barrelRadius(h.y0) + BR.stave / 2 && h.r1 > CLUTTER.barrelRadius(h.y1) + BR.stave / 2),
  'barrel hoops: in order, apart, between the heads, and outside the staves');
}
const clutterHouse = { width: 2.6, depth: 2.6, door: [-0.3, 0.5] };
const clutterProblems = new Set();
const kindsSeen = new Set();
let pileCount = 0;
for (let seed = 1; seed <= 100; seed++) {
  const piles = CLUTTER.aroundHouse(clutterHouse, seed);
  if (JSON.stringify(piles) !== JSON.stringify(CLUTTER.aroundHouse(clutterHouse, seed))) clutterProblems.add('the same seed gives the same piles');
  pileCount += piles.length;
  piles.forEach((p) => kindsSeen.add(p.kind));
  if (new Set(piles.map((p) => p.kind)).size !== piles.length) clutterProblems.add('each pile kind once at most');
  for (let i = 0; i < piles.length; i++) {
    for (let j = i + 1; j < piles.length; j++) if (CLUTTER.overlaps(piles[i].box, piles[j].box)) clutterProblems.add('no piles overlap');
  }
  const [hw, hd] = [clutterHouse.width / 2, clutterHouse.depth / 2];
  if (piles.some((p) => CLUTTER.overlaps(p.box, [-hw, -hd, hw, hd]))) clutterProblems.add('no pile is inside the house');
  if (piles.some((p) => CLUTTER.overlaps(p.box, [clutterHouse.door[0] - 0.3, hd, clutterHouse.door[1] + 0.3, hd + 3]))) clutterProblems.add('the ground in front of the door is clear');
  for (const p of piles) {
    const ext = CLUTTER.extent(p.items);
    if (Math.abs(ext[1]) > 1e-9) clutterProblems.add('the back of each pile is at z = 0');
    const inBox = p.items.every((item) => {
      const b = CLUTTER.placedBox(CLUTTER.footprint(item), p.at, p.turn);
      return b[0] >= p.box[0] - 1e-9 && b[1] >= p.box[1] - 1e-9 && b[2] <= p.box[2] + 1e-9 && b[3] <= p.box[3] + 1e-9;
    });
    if (!inBox) clutterProblems.add('every item is inside the box of its pile');
  }
}
expect(clutterProblems.size === 0 && kindsSeen.size === Object.keys(CLUTTER.PILES).length && pileCount >= 900,
  `crates and barrels around a house, 100 seeds: ${clutterProblems.size ? [...clutterProblems].join('; ') + ' FAILED; ' : ''}${kindsSeen.size} of ${Object.keys(CLUTTER.PILES).length} pile kinds, ${(pileCount / 100).toFixed(1)} piles per house`);
{
  expect(CLUTTER.segmentBoxDistance([-1, 0.5], [2, 0.5], [0, 0, 1, 1]) === 0 && Math.abs(CLUTTER.segmentBoxDistance([2, 0], [2, 1], [0, 0, 1, 1]) - 1) < 1e-9
    && Math.abs(CLUTTER.segmentBoxDistance([2, 2], [3, 3], [0, 0, 1, 1]) - Math.SQRT2) < 1e-9, 'segment to box distance: crossing, beside, and past a corner');
  const U = 2.8;
  const scatterProblems = new Set();
  let piles = 0;
  let buildings = 0;
  for (const [name, board] of [['unit scene', TOWN.units()], ['demo 1', TOWN.demo(1)], ['demo 2', TOWN.demo(2)]]) {
    const t = TOWN.build(board);
    const g = board.grid;
    const lines = t.faces.map((f) => {
      const [a, b] = f.halves.map((h) => [h.b[0] * U, h.b[1] * U]);
      let n = [-(b[1] - a[1]), b[0] - a[0]];
      const l = Math.hypot(n[0], n[1]);
      n = [n[0] / l, n[1] / l];
      if (n[0] * f.n[0] + n[1] * f.n[1] < 0) n = [-n[0], -n[1]];
      return { a, b, n, open: board.key(f.q) === null, at: [f.at[0] * U, f.at[1] * U] };
    });
    const doors = t.plan.buildings.map((bd) => lines[t.faces.findIndex((f) => f.owner === bd.id)]).filter(Boolean).map((l) => ({ at: l.at, n: l.n, width: 0.8 }));
    const spots = g.points.map((_, p) => p).filter((p) => board.key(p) === null && g.neighbors[p].some((q) => t.plan.building[q] >= 0)).map((p) => ({ at: [g.points[p][0] * U, g.points[p][1] * U], r: 0.25 * U }));
    const fieldBoxes = TOWN.fields(board).flatMap((f) => f.points).map((p) => [(g.points[p][0] - 0.5) * U, (g.points[p][1] - 0.5) * U, (g.points[p][0] + 0.5) * U, (g.points[p][1] + 0.5) * U]);
    const segments = lines.map((l) => ({ a: l.a, b: l.b, r: 0.02 }));
    const B = t.plan.buildings.length;
    const out = CLUTTER.scatter({ walls: lines.filter((l) => l.open).map((l) => ({ ...l, gap: 0.04 })), spots, doors, segments, boxes: fieldBoxes }, 5, { wallPiles: Math.round(1.5 * B), freePiles: Math.round(0.5 * B) });
    if (JSON.stringify(out) !== JSON.stringify(CLUTTER.scatter({ walls: lines.filter((l) => l.open).map((l) => ({ ...l, gap: 0.04 })), spots, doors, segments, boxes: fieldBoxes }, 5, { wallPiles: Math.round(1.5 * B), freePiles: Math.round(0.5 * B) }))) scatterProblems.add(`${name}: the same seed gives the same piles`);
    piles += out.length;
    buildings += B;
    for (let i = 0; i < out.length; i++) for (let j = i + 1; j < out.length; j++) if (CLUTTER.overlaps(out[i].box, out[j].box)) scatterProblems.add(`${name}: no piles overlap`);
    if (out.some((p) => segments.some((s) => CLUTTER.segmentBoxDistance(s.a, s.b, p.box) <= s.r))) scatterProblems.add(`${name}: no pile touches a wall`);
    if (out.some((p) => fieldBoxes.some((b) => CLUTTER.overlaps(p.box, b)))) scatterProblems.add(`${name}: no pile on a field`);
    if (out.some((p) => doors.some((d) => CLUTTER.overlaps(p.box, CLUTTER.doorZone(d))))) scatterProblems.add(`${name}: the ground in front of each door is clear`);
  }
  expect(scatterProblems.size === 0 && piles >= 1.6 * buildings, `crates and barrels in towns: ${scatterProblems.size ? [...scatterProblems].join('; ') + ' FAILED; ' : ''}${piles} piles for ${buildings} buildings`);
}

console.log(failed ? `${failed} checks failed` : 'all checks pass');
process.exit(failed ? 1 : 0);

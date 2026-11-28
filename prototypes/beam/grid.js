(function () {
  // A port of prototypes/grid-irregular (grid.rs, rng.rs). Points are [x, z] in grid units. Each cell lists
  // its 4 corners counterclockwise in x/z (the order of the standard cell: -x-z, +x-z, +x+z, -x+z).
  const STRAIGHT = 130;
  const MASK = (1n << 64n) - 1n;

  // The LCG of rng.rs, with f32 rounding, so a seed gives the same sequence as the Rust prototype.
  function lcg(state) {
    let s = BigInt.asUintN(64, BigInt(state));
    const next = () => {
      s = (s * 6364136223846793005n + 1442695040888963407n) & MASK;
      return Math.fround(Number(s >> 33n) / 2147483648);
    };
    return { next, below: (n) => Math.min(Math.floor(Math.fround(next() * n)), n - 1) };
  }

  const signedArea = (poly) => poly.reduce((s, a, k) => {
    const b = poly[(k + 1) % poly.length];
    return s + a[0] * b[1] - a[1] * b[0];
  }, 0) * 0.5;
  const edgeKey = (a, b) => (a < b ? `${a},${b}` : `${b},${a}`);
  const rotate = (v, angle) => [v[0] * Math.cos(angle) - v[1] * Math.sin(angle), v[0] * Math.sin(angle) + v[1] * Math.cos(angle)];
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
  const angleDeg = (a, b) => Math.abs(Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1])) * 180 / Math.PI;

  function fromCells(points, cells) {
    cells = cells.map((c) => (signedArea(c.map((p) => points[p])) < 0 ? [...c].reverse() : c));
    const n = points.length;
    const edges = new Map();
    const cellsOf = Array.from({ length: n }, () => []);
    cells.forEach((cell, c) => {
      for (let k = 0; k < 4; k++) {
        const [a, b] = [cell[k], cell[(k + 1) % 4]];
        const key = edgeKey(a, b);
        const e = edges.get(key) ?? { a: Math.min(a, b), b: Math.max(a, b), count: 0 };
        e.count++;
        edges.set(key, e);
        cellsOf[cell[k]].push(c);
      }
    });
    const boundary = new Array(n).fill(false);
    const neighbors = Array.from({ length: n }, () => []);
    for (const { a, b, count } of edges.values()) {
      if (count === 1) boundary[a] = boundary[b] = true;
      neighbors[a].push(b);
      neighbors[b].push(a);
    }
    const grid = { points, cells, boundary, neighbors, cellsOf, line: new Array(n).fill(null), square: null };
    updateLines(grid);
    return grid;
  }

  const angleBetween = (g, p, a, b) => angleDeg(sub(g.points[a], g.points[p]), sub(g.points[b], g.points[p]));

  function updateLines(g) {
    g.points.forEach((at, p) => {
      const dir = (q) => Math.atan2(g.points[q][1] - at[1], g.points[q][0] - at[0]);
      g.neighbors[p].sort((a, b) => dir(a) - dir(b));
      const ns = g.neighbors[p];
      let best = null;
      for (let i = 0; i < ns.length; i++) {
        for (const b of ns.slice(i + 1)) {
          const angle = angleBetween(g, p, ns[i], b);
          if (angle >= STRAIGHT && (!best || angle > best[0])) best = [angle, [ns[i], b]];
        }
      }
      g.line[p] = best ? best[1] : null;
    });
  }

  function relax(g, steps) {
    for (let s = 0; s < steps; s++) {
      const push = g.points.map(() => [0, 0]);
      const count = new Array(g.points.length).fill(0);
      for (const cell of g.cells) {
        const corners = cell.map((p) => g.points[p]);
        const center = [corners.reduce((t, c) => t + c[0], 0) / 4, corners.reduce((t, c) => t + c[1], 0) / 4];
        const size = corners.reduce((t, c) => t + Math.hypot(c[0] - center[0], c[1] - center[1]), 0) / 4;
        let toward = [0, 0];
        corners.forEach((c, k) => {
          const r = rotate(sub(c, center), -Math.PI / 2 * k);
          toward = [toward[0] + r[0], toward[1] + r[1]];
        });
        const len = Math.hypot(toward[0], toward[1]);
        const first = len > 0 ? [toward[0] / len * size, toward[1] / len * size] : [size, 0];
        cell.forEach((p, k) => {
          const t = rotate(first, Math.PI / 2 * k);
          push[p][0] += center[0] + t[0] - corners[k][0];
          push[p][1] += center[1] + t[1] - corners[k][1];
          count[p]++;
        });
      }
      g.points.forEach((pt, p) => {
        if (!g.boundary[p] && count[p] > 0) g.points[p] = [pt[0] + push[p][0] / count[p] * 0.5, pt[1] + push[p][1] / count[p] * 0.5];
      });
    }
  }

  // A square grid of points 1 unit apart, centered on the origin. Point (i, j) has the id j * size + i.
  function square(size) {
    const o = (size - 1) / 2;
    const points = [];
    for (let j = 0; j < size; j++) for (let i = 0; i < size; i++) points.push([i - o, j - o]);
    const id = (i, j) => j * size + i;
    const cells = [];
    for (let j = 0; j < size - 1; j++) for (let i = 0; i < size - 1; i++) cells.push([id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]);
    const grid = fromCells(points, cells);
    grid.square = size;
    return grid;
  }

  // A square grid bent by a smooth displacement field: every inner point keeps 4 neighbors, but the grid lines
  // curve. Each displacement component is a sum of 2 sine waves with random directions and phases (wavelength
  // `scale` and scale / 2, amplitude 1 and 0.35), so the largest move is `amount` grid units.
  function warped(size, seed, amount, scale) {
    const rng = lcg(BigInt(seed) * 40503n + 911n);
    const field = () => [[1, scale], [0.35, scale / 2]].map(([a, wavelength]) => {
      const angle = rng.next() * 2 * Math.PI;
      const k = (2 * Math.PI) / wavelength;
      return { a: a / 1.35, kx: Math.cos(angle) * k, kz: Math.sin(angle) * k, phase: rng.next() * 2 * Math.PI };
    });
    const fx = field();
    const fz = field();
    const at = (f, x, z) => f.reduce((s, w) => s + w.a * Math.sin(w.kx * x + w.kz * z + w.phase), 0);
    const grid = square(size);
    grid.points = grid.points.map(([x, z]) => [x + amount * at(fx, x, z), z + amount * at(fz, x, z)]);
    grid.square = null;
    updateLines(grid);
    return grid;
  }

  // The Townscaper grid: a hexagon of triangles (`radius` triangles from the center to a side, each `side`
  // long), random pairs joined into quads, every shape divided into 4-sided cells, then `steps` relax steps.
  function townscaper(radius, side, seed, steps) {
    const rng = lcg(BigInt(seed) * 2654435761n + 17n);
    const inside = (q, r) => Math.abs(q) <= radius && Math.abs(r) <= radius && Math.abs(q + r) <= radius;
    const points = [];
    const ids = new Map();
    for (let r = -radius; r <= radius; r++) {
      for (let q = -radius; q <= radius; q++) {
        if (!inside(q, r)) continue;
        ids.set(`${q},${r}`, points.length);
        points.push([(q + r * 0.5) * side, r * Math.sqrt(3) * 0.5 * side]);
      }
    }
    const triangles = [];
    for (let r = -radius; r <= radius; r++) {
      for (let q = -radius; q <= radius; q++) {
        for (const tri of [[[q, r], [q + 1, r], [q, r + 1]], [[q + 1, r], [q + 1, r + 1], [q, r + 1]]]) {
          if (tri.every(([a, b]) => inside(a, b))) triangles.push(tri.map(([a, b]) => ids.get(`${a},${b}`)));
        }
      }
    }
    const byEdge = new Map();
    triangles.forEach((tri, t) => {
      for (let k = 0; k < 3; k++) {
        const [a, b] = [tri[k], tri[(k + 1) % 3]];
        const key = edgeKey(a, b);
        if (!byEdge.has(key)) byEdge.set(key, { a: Math.min(a, b), b: Math.max(a, b), ts: [] });
        byEdge.get(key).ts.push(t);
      }
    });
    const shared = [...byEdge.values()].filter((e) => e.ts.length === 2).map((e) => [e.a, e.b, e.ts[0], e.ts[1]]);
    shared.sort((x, y) => x[0] - y[0] || x[1] - y[1] || x[2] - y[2] || x[3] - y[3]);
    for (let i = shared.length - 1; i >= 1; i--) {
      const j = rng.below(i + 1);
      [shared[i], shared[j]] = [shared[j], shared[i]];
    }
    const used = new Array(triangles.length).fill(false);
    const polygons = [];
    for (const [a, b, t, u] of shared) {
      if (used[t] || used[u]) continue;
      used[t] = used[u] = true;
      const other = triangles[u].find((p) => p !== a && p !== b);
      const tri = triangles[t];
      const k = [0, 1, 2].find((k) => edgeKey(tri[k], tri[(k + 1) % 3]) === edgeKey(a, b));
      polygons.push([tri[k], other, tri[(k + 1) % 3], tri[(k + 2) % 3]]);
    }
    triangles.forEach((tri, t) => !used[t] && polygons.push([...tri]));

    const middles = new Map();
    const middle = (a, b) => {
      const key = edgeKey(a, b);
      if (!middles.has(key)) {
        points.push([(points[a][0] + points[b][0]) / 2, (points[a][1] + points[b][1]) / 2]);
        middles.set(key, points.length - 1);
      }
      return middles.get(key);
    };
    const cells = [];
    for (let poly of polygons) {
      if (signedArea(poly.map((p) => points[p])) < 0) poly = [...poly].reverse();
      const n = poly.length;
      const center = points.length;
      points.push([poly.reduce((s, p) => s + points[p][0], 0) / n, poly.reduce((s, p) => s + points[p][1], 0) / n]);
      const mids = poly.map((p, k) => middle(p, poly[(k + 1) % n]));
      for (let k = 0; k < n; k++) cells.push([poly[k], mids[k], center, mids[(k + n - 1) % n]]);
    }
    const grid = fromCells(points, cells);
    relax(grid, steps);
    updateLines(grid);
    return grid;
  }

  const fillable = (g, p) => !g.boundary[p];

  // The neighbor of p that continues the grid line from q through p, if the line is straight enough.
  function opposite(g, p, q) {
    let best = null;
    for (const r of g.neighbors[p]) {
      if (r === q) continue;
      const angle = angleBetween(g, p, q, r);
      if (angle >= STRAIGHT && (!best || angle > best[0])) best = [angle, r];
    }
    return best ? best[1] : null;
  }

  // The other cell that shares the edge a-b with `cell`, or null.
  const across = (g, cell, a, b) => g.cellsOf[a].find((c) => c !== cell && g.cells[c].includes(b)) ?? null;

  const nearestPoint = (g, x, z) => {
    let best = -1;
    let d = Infinity;
    g.points.forEach((p, i) => {
      const e = Math.hypot(p[0] - x, p[1] - z);
      if (e < d) [best, d] = [i, e];
    });
    return { point: best, distance: d };
  };

  // Each grid line once, as [a, b] with a < b.
  const edges = (g) => g.neighbors.flatMap((ns, a) => ns.filter((b) => a < b).map((b) => [a, b]));

  // The grid and the key of each filled point (a number: points with the same key join into one building).
  function board(grid) {
    const keys = new Array(grid.points.length).fill(null);
    return {
      grid,
      keys,
      key: (p) => keys[p] ?? null,
      set(p, key) {
        if (!fillable(grid, p) || keys[p] === key) return false;
        keys[p] = key;
        return true;
      },
      clear: () => keys.fill(null),
    };
  }

  globalThis.GRID = { lcg, square, warped, townscaper, fillable, opposite, across, nearestPoint, edges, board, signedArea, edgeKey, STRAIGHT };
})();

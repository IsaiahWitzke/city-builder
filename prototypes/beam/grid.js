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

  globalThis.GRID = { lcg, square, fillable, opposite, across, nearestPoint, edges, board, signedArea, edgeKey, STRAIGHT };
})();

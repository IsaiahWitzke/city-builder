(function () {
  // Walking meeples: a cost grid over the town ground, A* from one point to another, and a smooth line to walk along.
  // Plain records in meters (x, z), no three.js. A cell costs 1 on open ground, less on a path (so routes keep to the
  // paths where they can), and Infinity where it is blocked (buildings, fields, trees, crates).

  function makeGrid({ x0, z0, x1, z1, cell }) {
    const nx = Math.max(1, Math.ceil((x1 - x0) / cell));
    const nz = Math.max(1, Math.ceil((z1 - z0) / cell));
    return { x0, z0, cell, nx, nz, cost: new Float32Array(nx * nz).fill(1) };
  }
  const cellOf = (g, [x, z]) => [Math.floor((x - g.x0) / g.cell), Math.floor((z - g.z0) / g.cell)];
  const centerOf = (g, i, j) => [g.x0 + (i + 0.5) * g.cell, g.z0 + (j + 0.5) * g.cell];
  const inside = (g, i, j) => i >= 0 && j >= 0 && i < g.nx && j < g.nz;
  const free = (g, i, j) => inside(g, i, j) && Number.isFinite(g.cost[j * g.nx + i]);

  // Every cell whose center is in the box [x0, z0, x1, z1] grown by pad is blocked.
  function block(g, [bx0, bz0, bx1, bz1], pad = 0) {
    const [i0, j0] = cellOf(g, [bx0 - pad, bz0 - pad]);
    const [i1, j1] = cellOf(g, [bx1 + pad, bz1 + pad]);
    for (let j = Math.max(0, j0); j <= Math.min(g.nz - 1, j1); j++) {
      for (let i = Math.max(0, i0); i <= Math.min(g.nx - 1, i1); i++) {
        const [x, z] = centerOf(g, i, j);
        if (x >= bx0 - pad && x <= bx1 + pad && z >= bz0 - pad && z <= bz1 + pad) g.cost[j * g.nx + i] = Infinity;
      }
    }
  }

  // Free cells within r of the segment a-b cost at most c.
  function cheapen(g, a, b, r, c) {
    const [i0, j0] = cellOf(g, [Math.min(a[0], b[0]) - r, Math.min(a[1], b[1]) - r]);
    const [i1, j1] = cellOf(g, [Math.max(a[0], b[0]) + r, Math.max(a[1], b[1]) + r]);
    const [dx, dz] = [b[0] - a[0], b[1] - a[1]];
    const l2 = dx * dx + dz * dz;
    for (let j = Math.max(0, j0); j <= Math.min(g.nz - 1, j1); j++) {
      for (let i = Math.max(0, i0); i <= Math.min(g.nx - 1, i1); i++) {
        const k = j * g.nx + i;
        if (!Number.isFinite(g.cost[k])) continue;
        const [x, z] = centerOf(g, i, j);
        const t = l2 > 0 ? Math.max(0, Math.min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / l2)) : 0;
        if (Math.hypot(x - a[0] - dx * t, z - a[1] - dz * t) <= r) g.cost[k] = Math.min(g.cost[k], c);
      }
    }
  }

  // The free cell nearest to a point, within maxRing rings of cells, or null.
  function nearestFree(g, p, maxRing = 12) {
    const [ci, cj] = cellOf(g, p);
    let best = null;
    for (let ring = 0; ring <= maxRing && !best; ring++) {
      for (let j = cj - ring; j <= cj + ring; j++) {
        for (let i = ci - ring; i <= ci + ring; i++) {
          if (Math.max(Math.abs(i - ci), Math.abs(j - cj)) !== ring || !free(g, i, j)) continue;
          const [x, z] = centerOf(g, i, j);
          const d = Math.hypot(x - p[0], z - p[1]);
          if (!best || d < best.d) best = { i, j, d };
        }
      }
    }
    return best;
  }

  // A* over the cells with 8 neighbors (a diagonal step only when both side cells are free, so it never cuts a
  // blocked corner). A step costs its length × the mean cost of the 2 cells. The heuristic is the octile distance
  // × the cheapest cost in the grid, so the route is the cheapest one. Returns the cell centers from a to b, with a
  // and b themselves at the ends, or null when b cannot be reached.
  function findPath(g, a, b) {
    const s = nearestFree(g, a);
    const t = nearestFree(g, b);
    if (!s || !t) return null;
    const n = g.nx * g.nz;
    let cheapest = Infinity;
    for (let k = 0; k < n; k++) cheapest = Math.min(cheapest, g.cost[k]);
    const gScore = new Float64Array(n).fill(Infinity);
    const from = new Int32Array(n).fill(-1);
    const closed = new Uint8Array(n);
    const heap = [];
    const fOf = new Float64Array(n);
    const push = (k) => {
      heap.push(k);
      for (let c = heap.length - 1; c > 0;) {
        const p = (c - 1) >> 1;
        if (fOf[heap[p]] <= fOf[heap[c]]) break;
        [heap[p], heap[c]] = [heap[c], heap[p]];
        c = p;
      }
    };
    const pop = () => {
      const top = heap[0];
      const last = heap.pop();
      if (heap.length) {
        heap[0] = last;
        for (let c = 0; ;) {
          const [l, r] = [2 * c + 1, 2 * c + 2];
          let m = c;
          if (l < heap.length && fOf[heap[l]] < fOf[heap[m]]) m = l;
          if (r < heap.length && fOf[heap[r]] < fOf[heap[m]]) m = r;
          if (m === c) break;
          [heap[m], heap[c]] = [heap[c], heap[m]];
          c = m;
        }
      }
      return top;
    };
    const h = (i, j) => {
      const [dx, dz] = [Math.abs(i - t.i), Math.abs(j - t.j)];
      return (Math.max(dx, dz) + (Math.SQRT2 - 1) * Math.min(dx, dz)) * g.cell * cheapest;
    };
    const sk = s.j * g.nx + s.i;
    const tk = t.j * g.nx + t.i;
    gScore[sk] = 0;
    fOf[sk] = h(s.i, s.j);
    push(sk);
    while (heap.length) {
      const k = pop();
      if (closed[k]) continue;
      if (k === tk) break;
      closed[k] = 1;
      const [i, j] = [k % g.nx, Math.floor(k / g.nx)];
      for (let dj = -1; dj <= 1; dj++) {
        for (let di = -1; di <= 1; di++) {
          if (!di && !dj) continue;
          const [ni, nj] = [i + di, j + dj];
          if (!free(g, ni, nj) || (di && dj && !(free(g, i + di, j) && free(g, i, j + dj)))) continue;
          const nk = nj * g.nx + ni;
          if (closed[nk]) continue;
          const step = (di && dj ? Math.SQRT2 : 1) * g.cell * 0.5 * (g.cost[k] + g.cost[nk]);
          if (gScore[k] + step < gScore[nk]) {
            gScore[nk] = gScore[k] + step;
            from[nk] = k;
            fOf[nk] = gScore[nk] + h(ni, nj);
            push(nk);
          }
        }
      }
    }
    if (!Number.isFinite(gScore[tk])) return null;
    const cells = [];
    for (let k = tk; k !== -1; k = from[k]) cells.push(centerOf(g, k % g.nx, Math.floor(k / g.nx)));
    cells.reverse();
    return [a, ...cells, b];
  }

  // Drops the points in the middle of straight runs, then cuts the corners (Chaikin, `rounds` times): each segment
  // keeps its middle half, so the staircase of grid steps becomes a smooth curve. The ends stay.
  function smooth(points, rounds = 3) {
    let p = points.filter((q, i) => {
      if (i === 0 || i === points.length - 1) return true;
      const [a, b] = [points[i - 1], points[i + 1]];
      return Math.abs((q[0] - a[0]) * (b[1] - a[1]) - (q[1] - a[1]) * (b[0] - a[0])) > 1e-9;
    });
    for (let r = 0; r < rounds && p.length > 2; r++) {
      const out = [p[0]];
      for (let i = 0; i < p.length - 1; i++) {
        const [a, b] = [p[i], p[i + 1]];
        if (i > 0) out.push([0.75 * a[0] + 0.25 * b[0], 0.75 * a[1] + 0.25 * b[1]]);
        if (i < p.length - 2) out.push([0.25 * a[0] + 0.75 * b[0], 0.25 * a[1] + 0.75 * b[1]]);
      }
      out.push(p[p.length - 1]);
      p = out;
    }
    return p;
  }

  // A line to walk along: its length, and the point and the unit direction at a distance s along it.
  function route(points) {
    const acc = [0];
    for (let i = 1; i < points.length; i++) acc.push(acc[i - 1] + Math.hypot(points[i][0] - points[i - 1][0], points[i][1] - points[i - 1][1]));
    const length = acc[acc.length - 1];
    function at(s) {
      s = Math.max(0, Math.min(length, s));
      let lo = 0, hi = acc.length - 1;
      while (hi - lo > 1) {
        const mid = (lo + hi) >> 1;
        if (acc[mid] <= s) lo = mid;
        else hi = mid;
      }
      const [a, b] = [points[lo], points[Math.min(lo + 1, points.length - 1)]];
      const seg = acc[Math.min(lo + 1, acc.length - 1)] - acc[lo];
      const t = seg > 0 ? (s - acc[lo]) / seg : 0;
      const d = seg > 0 ? [(b[0] - a[0]) / seg, (b[1] - a[1]) / seg] : [0, 1];
      return { p: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], dir: d };
    }
    return { points, length, at };
  }

  globalThis.WALK = { makeGrid, block, cheapen, nearestFree, findPath, smooth, route, cellOf, centerOf, free };
})();

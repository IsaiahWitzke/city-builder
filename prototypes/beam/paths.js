(function () {
  // Dirt paths as lines in meters. A line is { a, b, r }: a capsule from a to b with half width r (a dot when a
  // equals b). bake turns the lines into a distance field on a grid of cells: the signed distance to the edge of the
  // union of the capsules, then blurred, so corners and T joins get rounded inside corners. (A smooth min would
  // bulge the path where 2 straight pieces meet; the blur keeps straight edges where they are.)

  function nearestOnSegment(p, a, b) {
    const dx = b[0] - a[0];
    const dz = b[1] - a[1];
    const l2 = dx * dx + dz * dz;
    const t = l2 > 0 ? Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2)) : 0;
    const q = [a[0] + dx * t, a[1] + dz * t];
    return { q, d: Math.hypot(p[0] - q[0], p[1] - q[1]) };
  }

  // The lines of a path network (TOWN.paths) on a grid, with grid points scaled by unit: one line for each edge,
  // and a dot for each path point with no path neighbor.
  function networkLines(grid, net, unit, r) {
    const at = (p) => [grid.points[p][0] * unit, grid.points[p][1] * unit];
    const joined = new Set(net.edges.flat());
    return [
      ...net.edges.map(([p, q]) => ({ a: at(p), b: at(q), r })),
      ...net.points.filter((p) => !joined.has(p)).map((p) => ({ a: at(p), b: at(p), r })),
    ];
  }

  function hash(i, j, s) {
    let h = Math.imul(i, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(s, 982451653);
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    h ^= h >>> 16;
    return (h >>> 0) / 4294967296;
  }

  // Smooth value noise in -1..1 (2 octaves), so neighbor points move about the same way.
  function noise(x, z, s) {
    const octave = (x, z, s) => {
      const i = Math.floor(x), j = Math.floor(z);
      const fx = x - i, fz = z - j;
      const u = fx * fx * (3 - 2 * fx), v = fz * fz * (3 - 2 * fz);
      const top = hash(i, j, s) + (hash(i + 1, j, s) - hash(i, j, s)) * u;
      const bottom = hash(i, j + 1, s) + (hash(i + 1, j + 1, s) - hash(i, j + 1, s)) * u;
      return top + (bottom - top) * v;
    };
    return 2 * ((octave(x, z, s) + 0.5 * octave(2 * x + 17.3, 2 * z + 5.1, s + 1)) / 1.5) - 1;
  }

  // The centripetal Catmull-Rom point between p1 and p2 at t (0 to 1); no loops or cusps when the points are uneven.
  function catmull(p0, p1, p2, p3, t) {
    const knot = (a, b) => Math.max(1e-6, Math.sqrt(Math.hypot(b[0] - a[0], b[1] - a[1])));
    const t1 = knot(p0, p1), t2 = t1 + knot(p1, p2), t3 = t2 + knot(p2, p3);
    const tt = t1 + (t2 - t1) * t;
    const mix = (a, b, ta, tb) => {
      const w = (tt - ta) / (tb - ta);
      return [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w];
    };
    const a1 = mix(p0, p1, 0, t1), a2 = mix(p1, p2, t1, t2), a3 = mix(p2, p3, t2, t3);
    return mix(mix(a1, a2, 0, t2), mix(a2, a3, t1, t3), t1, t2);
  }

  // The runs of a path network between junctions and dead ends (points with other than 2 path neighbors), as lists of
  // point ids. A closed loop is one run that ends where it starts.
  function chains(net) {
    const adj = new Map(net.points.map((p) => [p, []]));
    for (const [p, q] of net.edges) {
      adj.get(p).push(q);
      adj.get(q).push(p);
    }
    const used = new Set();
    const key = (p, q) => (p < q ? `${p},${q}` : `${q},${p}`);
    const walk = (start, next) => {
      const run = [start];
      let [prev, at] = [start, next];
      used.add(key(start, next));
      for (;;) {
        run.push(at);
        if (adj.get(at).length !== 2) break;
        const nx = adj.get(at).find((q) => q !== prev && !used.has(key(at, q)));
        if (nx === undefined) break;
        used.add(key(at, nx));
        [prev, at] = [at, nx];
      }
      return run;
    };
    const out = [];
    for (const p of net.points) if (adj.get(p).length !== 2) for (const q of adj.get(p)) if (!used.has(key(p, q))) out.push(walk(p, q));
    for (const [p, q] of net.edges) if (!used.has(key(p, q))) out.push(walk(p, q));
    return out;
  }

  // The center lines of a path network as curves, cut into short capsules (about step long). Each path point moves by
  // smooth noise (up to bend meters, wavelength scale), each edge gets a midpoint moved sideways (up to mid meters, at
  // half the wavelength), and a Catmull-Rom spline runs through these points along each run. A move is never larger
  // than the room at its grid position: the Chebyshev distance to the square (half size `half`) around each blocked
  // point, less keep and r. So the path edge stays at least keep from those squares at the points and midpoints.
  // Returns the lines, and the moved points by point id (meters).
  function curvedLines(grid, net, unit, { r, bend = 0, scale = 8, mid = 0, step = 0.3, seed = 0, blocked = [], half = unit / 2, keep = 0 }) {
    const at = (p) => [grid.points[p][0] * unit, grid.points[p][1] * unit];
    const room = (x) => blocked.reduce((m, b) => Math.min(m, Math.max(Math.abs(x[0] - b[0]), Math.abs(x[1] - b[1])) - half - keep - r), Infinity);
    const clamp = (v, limit) => {
      const l = Math.hypot(v[0], v[1]);
      const k = l > Math.max(0, limit) ? Math.max(0, limit) / l : 1;
      return [v[0] * k, v[1] * k];
    };
    const moved = new Map(net.points.map((p) => {
      const x = at(p);
      const v = clamp([bend * noise(x[0] / scale, x[1] / scale, seed * 7 + 1), bend * noise(x[0] / scale, x[1] / scale, seed * 7 + 2)], room(x));
      return [p, [x[0] + v[0], x[1] + v[1]]];
    }));
    const middle = (p, q) => {
      const [a, b] = [moved.get(p), moved.get(q)];
      const m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
      const g = [(at(p)[0] + at(q)[0]) / 2, (at(p)[1] + at(q)[1]) / 2];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      const side = mid * noise((2 * g[0]) / scale, (2 * g[1]) / scale, seed * 7 + 3);
      const v = clamp([(-(b[1] - a[1]) / l) * side, ((b[0] - a[0]) / l) * side], room(g) - Math.hypot(m[0] - g[0], m[1] - g[1]));
      return [m[0] + v[0], m[1] + v[1]];
    };
    const lines = [];
    for (const run of chains(net)) {
      const closed = run.length > 2 && run[0] === run[run.length - 1];
      const ctrl = run.flatMap((p, i) => (i < run.length - 1 ? [moved.get(p), middle(p, run[i + 1])] : [moved.get(p)]));
      const n = ctrl.length;
      const reflect = (a, b) => [2 * a[0] - b[0], 2 * a[1] - b[1]];
      for (let i = 0; i < n - 1; i++) {
        const [p1, p2] = [ctrl[i], ctrl[i + 1]];
        const p0 = i > 0 ? ctrl[i - 1] : closed ? ctrl[n - 2] : reflect(p1, p2);
        const p3 = i + 2 < n ? ctrl[i + 2] : closed ? ctrl[1] : reflect(p2, p1);
        const k = Math.max(1, Math.ceil(Math.hypot(p2[0] - p1[0], p2[1] - p1[1]) / step));
        let prev = p1;
        for (let s = 1; s <= k; s++) {
          const q = s === k ? p2 : catmull(p0, p1, p2, p3, s / k);
          lines.push({ a: prev, b: q, r });
          prev = q;
        }
      }
    }
    const joined = new Set(net.edges.flat());
    for (const p of net.points) if (!joined.has(p)) lines.push({ a: moved.get(p), b: moved.get(p), r });
    return { lines, moved };
  }

  // A branch from each door ({ at, n } in meters) to the nearest point on the center lines, when that point is at most
  // reach away. With out > 0 and a door normal n, the branch leaves the door straight out and curves into the path: a
  // quadratic Bézier with its control point min(out, 0.6 × the distance) in front of the door, cut into capsules about
  // step long.
  function doorLines(doors, lines, { reach, r, out = 0, step = 0.3 }) {
    const result = [];
    for (const door of doors) {
      let best = null;
      for (const line of lines) {
        const hit = nearestOnSegment(door.at, line.a, line.b);
        if (!best || hit.d < best.d) best = hit;
      }
      if (!best || best.d > reach) continue;
      if (!(out > 0 && door.n)) {
        result.push({ a: door.at, b: best.q, r });
        continue;
      }
      const [a, q] = [door.at, best.q];
      const lift = Math.min(out, 0.6 * best.d);
      const c = [a[0] + door.n[0] * lift, a[1] + door.n[1] * lift];
      const k = Math.max(1, Math.ceil((lift + Math.hypot(q[0] - c[0], q[1] - c[1])) / step));
      let prev = a;
      for (let s = 1; s <= k; s++) {
        const t = s / k;
        const p = s === k ? q : [0, 1].map((i) => (1 - t) * (1 - t) * a[i] + 2 * (1 - t) * t * c[i] + t * t * q[i]);
        result.push({ a: prev, b: p, r });
        prev = p;
      }
    }
    return result;
  }

  // A separable Gaussian blur (sigma in cells) of an nx × nz field, in place.
  function blur(data, nx, nz, sigma) {
    const r = Math.ceil(2 * sigma);
    if (r < 1) return;
    const w = Array.from({ length: 2 * r + 1 }, (_, k) => Math.exp(-((k - r) ** 2) / (2 * sigma * sigma)));
    const sum = w.reduce((s, x) => s + x, 0);
    const kernel = w.map((x) => x / sum);
    const tmp = new Float32Array(data.length);
    const pass = (src, dst, n, m, at) => {
      for (let b = 0; b < m; b++) {
        for (let a = 0; a < n; a++) {
          let v = 0;
          for (let k = -r; k <= r; k++) v += kernel[k + r] * src[at(Math.min(n - 1, Math.max(0, a + k)), b)];
          dst[at(a, b)] = v;
        }
      }
    };
    pass(data, tmp, nx, nz, (i, j) => j * nx + i);
    pass(tmp, data, nz, nx, (j, i) => j * nx + i);
  }

  // The signed distance from p to a rectangle { at, half: [hx, hz], yaw } with corners rounded by r. yaw turns the
  // rectangle as rotation.y turns an object in three.js.
  function rectDistance(p, { at, half, yaw = 0 }, r) {
    const [dx, dz] = [p[0] - at[0], p[1] - at[1]];
    const [c, s] = [Math.cos(yaw), Math.sin(yaw)];
    const qx = Math.abs(dx * c - dz * s) - (half[0] - r);
    const qz = Math.abs(dx * s + dz * c) - (half[1] - r);
    return Math.hypot(Math.max(qx, 0), Math.max(qz, 0)) + Math.min(Math.max(qx, qz), 0) - r;
  }

  // bounds: { x0, z0, x1, z1 }. Cell (i, j) has its center at x0 + (i + 0.5) × cell size, and j runs along z. The
  // field is capped at cap (far from every shape); each shape only changes the cells within cap of it. A shape is a
  // line { a, b, r }, or a dirt yard { rect, r } (see rectDistance). round: the blur sigma in meters.
  function bake(lines, bounds, res, { round = 0, cap = 2 } = {}) {
    const nx = Math.max(2, Math.ceil((bounds.x1 - bounds.x0) / res));
    const nz = Math.max(2, Math.ceil((bounds.z1 - bounds.z0) / res));
    const sx = (bounds.x1 - bounds.x0) / nx;
    const sz = (bounds.z1 - bounds.z0) / nz;
    const data = new Float32Array(nx * nz).fill(cap);
    for (const shape of lines) {
      const { r } = shape;
      const [a, b, reach, dist] = shape.rect
        ? [shape.rect.at, shape.rect.at, Math.hypot(...shape.rect.half) + cap, (p) => rectDistance(p, shape.rect, r)]
        : [shape.a, shape.b, r + cap, (p) => nearestOnSegment(p, shape.a, shape.b).d - r];
      const i0 = Math.max(0, Math.floor((Math.min(a[0], b[0]) - reach - bounds.x0) / sx));
      const i1 = Math.min(nx - 1, Math.ceil((Math.max(a[0], b[0]) + reach - bounds.x0) / sx));
      const j0 = Math.max(0, Math.floor((Math.min(a[1], b[1]) - reach - bounds.z0) / sz));
      const j1 = Math.min(nz - 1, Math.ceil((Math.max(a[1], b[1]) + reach - bounds.z0) / sz));
      for (let j = j0; j <= j1; j++) {
        const z = bounds.z0 + (j + 0.5) * sz;
        for (let i = i0; i <= i1; i++) {
          const k = j * nx + i;
          data[k] = Math.min(data[k], dist([bounds.x0 + (i + 0.5) * sx, z]));
        }
      }
    }
    blur(data, nx, nz, round / Math.min(sx, sz));
    return { data, nx, nz, bounds, cap };
  }

  globalThis.PATHS = { networkLines, curvedLines, chains, doorLines, bake, nearestOnSegment, rectDistance, noise };
})();

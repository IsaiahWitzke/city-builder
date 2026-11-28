(function () {
  // A board-game meeple: the outline of the reference picture, extruded to a slab. Meters, feet on y = 0, x across, the
  // front toward +z. With no edge radius the mesh is an exact prism; with a radius, BLOB.surface of the rounded slab.
  // HALF was traced once from the picture's pixels (marching squares, then simplified): the right half, from the top of
  // the head down to the top of the leg gap, in units of the height. The outline is as wide as it is tall.
  const HALF = [[0, 1], [0.0475, 0.9945], [0.0775, 0.9831], [0.0975, 0.97], [0.1195, 0.9476], [0.1379, 0.9176], [0.1488, 0.8876],
    [0.1625, 0.7908], [0.1825, 0.7808], [0.3325, 0.7286], [0.4275, 0.6791], [0.4547, 0.6576], [0.4782, 0.6326], [0.4948, 0.6026],
    [0.4999, 0.5726], [0.4941, 0.5375], [0.4845, 0.5175], [0.4675, 0.5002], [0.4525, 0.4912], [0.4175, 0.4812], [0.3025, 0.4738],
    [0.2832, 0.4625], [0.2789, 0.4525], [0.2813, 0.4325], [0.2955, 0.3975], [0.3842, 0.2375], [0.4341, 0.1325], [0.4492, 0.0875],
    [0.4573, 0.0375], [0.4543, 0.0175], [0.4453, 0.0075], [0.4275, 0.0009], [0.4025, 0], [0.1675, 0.0001], [0.1425, 0.0054],
    [0.1153, 0.0325], [0.0282, 0.1725], [0.0125, 0.1895], [0, 0.1948]];
  const OUTLINE = [...HALF, ...HALF.slice(1, -1).reverse().map(([x, y]) => [-x, y])];
  const DEPTH = 0.35;

  function polygon(px, py, pts) {
    let d = (px - pts[0][0]) ** 2 + (py - pts[0][1]) ** 2;
    let s = 1;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i, i++) {
      const ex = pts[j][0] - pts[i][0], ey = pts[j][1] - pts[i][1];
      const wx = px - pts[i][0], wy = py - pts[i][1];
      const t = Math.min(1, Math.max(0, (wx * ex + wy * ey) / (ex * ex + ey * ey)));
      d = Math.min(d, (wx - ex * t) ** 2 + (wy - ey * t) ** 2);
      const a = py >= pts[i][1], b = py < pts[j][1], c = ex * wy > ey * wx;
      if ((a && b && c) || (!a && !b && !c)) s = -s;
    }
    return s * Math.sqrt(d);
  }

  // The 2D distance d2 pushed out along z to a slab of the given depth, with every edge rounded by `edge`.
  function extrude(d2, z, depth, edge) {
    const wx = d2 + edge, wz = Math.abs(z) - depth / 2 + edge;
    return Math.min(Math.max(wx, wz), 0) + Math.hypot(Math.max(wx, 0), Math.max(wz, 0)) - edge;
  }

  // edge: the radius of the rounded edges, in units of the height.
  function distance(height, edge = 0) {
    return (x, y, z) => height * extrude(polygon(x / height, y / height, OUTLINE), z / height, DEPTH, edge);
  }

  const cross = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);

  // Ear clipping of a counterclockwise simple polygon.
  function triangulate(pts) {
    const idx = pts.map((_, i) => i);
    const tris = [];
    const inside = (p, a, b, c) => cross(a, b, p) >= 0 && cross(b, c, p) >= 0 && cross(c, a, p) >= 0;
    while (idx.length > 3) {
      const n = idx.length;
      const k = idx.findIndex((_, k) => {
        const [i0, i1, i2] = [idx[(k + n - 1) % n], idx[k], idx[(k + 1) % n]];
        return cross(pts[i0], pts[i1], pts[i2]) > 0 && !idx.some((j) => j !== i0 && j !== i1 && j !== i2 && inside(pts[j], pts[i0], pts[i1], pts[i2]));
      });
      if (k < 0) break;
      tris.push([idx[(k + n - 1) % n], idx[k], idx[(k + 1) % n]]);
      idx.splice(k, 1);
    }
    tris.push(idx);
    return tris;
  }

  // The outline pushed straight out to a slab: flat front and back faces, and side walls whose normals are smooth
  // along the outline, except at corners sharper than 35°, which stay sharp.
  function prism(height) {
    const ccw = OUTLINE.reduce((s, p, i) => s + cross([0, 0], p, OUTLINE[(i + 1) % OUTLINE.length]), 0) > 0;
    const pts = (ccw ? OUTLINE : [...OUTLINE].reverse()).map(([x, y]) => [x * height, y * height]);
    const n = pts.length;
    const hz = (DEPTH / 2) * height;
    const positions = [], normals = [], indices = [];
    const vertex = (p, z, nrm) => (positions.push(p[0], p[1], z), normals.push(...nrm), positions.length / 3 - 1);
    const tris = triangulate(pts);
    for (const side of [1, -1]) {
      const first = positions.length / 3;
      pts.forEach((p) => vertex(p, side * hz, [0, 0, side]));
      for (const [a, b, c] of tris) indices.push(...(side > 0 ? [a, b, c] : [a, c, b]).map((i) => first + i));
    }
    const out = pts.map((p, i) => {
      const q = pts[(i + 1) % n];
      const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
      return [(q[1] - p[1]) / l, -(q[0] - p[0]) / l, 0];
    });
    const at = (i, e) => {
      const other = out[e === i ? (i + n - 1) % n : (i + 1) % n];
      const own = out[e];
      if (own[0] * other[0] + own[1] * other[1] < Math.cos((35 * Math.PI) / 180)) return own;
      const s = [own[0] + other[0], own[1] + other[1]];
      const l = Math.hypot(...s);
      return [s[0] / l, s[1] / l, 0];
    };
    for (let e = 0; e < n; e++) {
      const f = (e + 1) % n;
      const [a, b] = [vertex(pts[e], hz, at(e, e)), vertex(pts[f], hz, at(f, e))];
      const [c, d] = [vertex(pts[f], -hz, at(f, e)), vertex(pts[e], -hz, at(e, e))];
      indices.push(a, d, c, a, c, b);
    }
    return { positions, normals, indices };
  }

  function mesh({ height = 1.6, cell = 0.02, edge = 0 } = {}) {
    if (edge <= 0) return prism(height);
    const [hx, hz] = [0.5 * height + 2 * cell, (DEPTH / 2) * height + 2 * cell];
    return BLOB.surface(distance(height, edge), [-hx, -2 * cell, -hz, hx, height + 2 * cell, hz], cell);
  }

  globalThis.MEEPLE = { OUTLINE, DEPTH, distance, mesh };
})();

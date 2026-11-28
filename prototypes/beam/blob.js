(function () {
  // A mesh of the smooth union of rounded boxes: the signed distance of each box, joined with a polynomial smooth min
  // (radius k), so where 2 boxes meet the surface curves into the corner (a reverse bevel) instead of a crease. The
  // mesh comes from surface nets on a grid of cells (one vertex in each cell that the surface crosses, at the mean of
  // the crossings on its edges, and one quad for each grid edge that the surface crosses), and the normals from the
  // gradient of the distance. So it is done once when a tree is built, not in a shader.
  // A box: { x, y, z } center, { hx, hy, hz } half size, yaw (turn about y, as three.js rotation.y), r corner radius.

  function distance(boxes, k) {
    const parts = boxes.map((b) => ({ ...b, c: Math.cos(b.yaw || 0), s: Math.sin(b.yaw || 0) }));
    return (x, y, z) => {
      let d = Infinity;
      for (const b of parts) {
        const px = x - b.x, py = y - b.y, pz = z - b.z;
        const lx = b.c * px - b.s * pz, lz = b.s * px + b.c * pz;
        const qx = Math.abs(lx) - b.hx + b.r, qy = Math.abs(py) - b.hy + b.r, qz = Math.abs(lz) - b.hz + b.r;
        const e = Math.hypot(Math.max(qx, 0), Math.max(qy, 0), Math.max(qz, 0)) + Math.min(Math.max(qx, qy, qz), 0) - b.r;
        if (k > 0 && d !== Infinity) {
          const h = Math.max(k - Math.abs(d - e), 0) / k;
          d = Math.min(d, e) - h * h * k * 0.25;
        } else d = Math.min(d, e);
      }
      return d;
    };
  }

  function mesh(boxes, { k = 0, cell = 0.05 } = {}) {
    const sd = distance(boxes, k);
    const pad = k + 2 * cell;
    let [x0, y0, z0, x1, y1, z1] = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (const b of boxes) {
      const ext = Math.hypot(b.hx, b.hz);
      [x0, x1, y0, y1, z0, z1] = [Math.min(x0, b.x - ext), Math.max(x1, b.x + ext), Math.min(y0, b.y - b.hy), Math.max(y1, b.y + b.hy), Math.min(z0, b.z - ext), Math.max(z1, b.z + ext)];
    }
    return surface(sd, [x0 - pad, y0 - pad, z0 - pad, x1 + pad, y1 + pad, z1 + pad], cell);
  }

  // Surface nets of any signed distance sd(x, y, z) inside bounds [x0, y0, z0, x1, y1, z1], which must hold the
  // whole surface with at least one cell to spare.
  function surface(sd, [x0, y0, z0, x1, y1, z1], cell) {
    const nx = Math.ceil((x1 - x0) / cell), ny = Math.ceil((y1 - y0) / cell), nz = Math.ceil((z1 - z0) / cell);
    const vi = (i, j, k2) => i + (nx + 1) * (j + (ny + 1) * k2);
    const at = (i, j, k2) => [x0 + i * cell, y0 + j * cell, z0 + k2 * cell];
    const value = new Float32Array((nx + 1) * (ny + 1) * (nz + 1));
    for (let k2 = 0; k2 <= nz; k2++) for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) value[vi(i, j, k2)] = sd(...at(i, j, k2));

    const corners = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1], [1, 1, 1]];
    const edges = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
    const ci = (i, j, k2) => i + nx * (j + ny * k2);
    const cellVertex = new Int32Array(nx * ny * nz).fill(-1);
    const positions = [];
    for (let k2 = 0; k2 < nz; k2++) {
      for (let j = 0; j < ny; j++) {
        for (let i = 0; i < nx; i++) {
          const v = corners.map(([a, b, c]) => value[vi(i + a, j + b, k2 + c)]);
          if (v.every((x) => x < 0) || v.every((x) => x >= 0)) continue;
          let sx = 0, sy = 0, sz = 0, n = 0;
          for (const [a, b] of edges) {
            if ((v[a] < 0) === (v[b] < 0)) continue;
            const t = v[a] / (v[a] - v[b]);
            const pa = corners[a], pb = corners[b];
            sx += pa[0] + (pb[0] - pa[0]) * t;
            sy += pa[1] + (pb[1] - pa[1]) * t;
            sz += pa[2] + (pb[2] - pa[2]) * t;
            n++;
          }
          cellVertex[ci(i, j, k2)] = positions.length / 3;
          positions.push(x0 + (i + sx / n) * cell, y0 + (j + sy / n) * cell, z0 + (k2 + sz / n) * cell);
        }
      }
    }

    const e = cell * 0.5;
    const grad = (x, y, z) => {
      const g = [sd(x + e, y, z) - sd(x - e, y, z), sd(x, y + e, z) - sd(x, y - e, z), sd(x, y, z + e) - sd(x, y, z - e)];
      const l = Math.hypot(...g) || 1;
      return g.map((c) => c / l);
    };
    const normals = [];
    for (let p = 0; p < positions.length; p += 3) normals.push(...grad(positions[p], positions[p + 1], positions[p + 2]));

    // A quad for each grid edge with a sign change, between the 4 cells around it; each triangle faces along the
    // gradient (outward).
    const indices = [];
    const tri = (a, b, c) => {
      const P = (q) => [positions[3 * q], positions[3 * q + 1], positions[3 * q + 2]];
      const [pa, pb, pc] = [P(a), P(b), P(c)];
      const u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
      const w = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
      const nrm = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
      const g = [0, 1, 2].map((m) => normals[3 * a + m] + normals[3 * b + m] + normals[3 * c + m]);
      if (nrm[0] * g[0] + nrm[1] * g[1] + nrm[2] * g[2] >= 0) indices.push(a, b, c);
      else indices.push(a, c, b);
    };
    const quad = (cs) => {
      const q = cs.map(([i, j, k2]) => cellVertex[ci(i, j, k2)]);
      if (q.some((x) => x < 0)) return;
      tri(q[0], q[1], q[2]);
      tri(q[0], q[2], q[3]);
    };
    for (let k2 = 1; k2 < nz; k2++) {
      for (let j = 1; j < ny; j++) {
        for (let i = 0; i < nx; i++) {
          if ((value[vi(i, j, k2)] < 0) !== (value[vi(i + 1, j, k2)] < 0)) quad([[i, j - 1, k2 - 1], [i, j, k2 - 1], [i, j, k2], [i, j - 1, k2]]);
        }
      }
    }
    for (let k2 = 1; k2 < nz; k2++) {
      for (let j = 0; j < ny; j++) {
        for (let i = 1; i < nx; i++) {
          if ((value[vi(i, j, k2)] < 0) !== (value[vi(i, j + 1, k2)] < 0)) quad([[i - 1, j, k2 - 1], [i, j, k2 - 1], [i, j, k2], [i - 1, j, k2]]);
        }
      }
    }
    for (let k2 = 0; k2 < nz; k2++) {
      for (let j = 1; j < ny; j++) {
        for (let i = 1; i < nx; i++) {
          if ((value[vi(i, j, k2)] < 0) !== (value[vi(i, j, k2 + 1)] < 0)) quad([[i - 1, j - 1, k2], [i, j - 1, k2], [i, j, k2], [i - 1, j, k2]]);
        }
      }
    }
    return { positions, normals, indices, distance: sd };
  }

  globalThis.BLOB = { mesh, distance, surface };
})();

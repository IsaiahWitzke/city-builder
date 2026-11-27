(function () {
// A box with beveled edges, along z. `c` is the bevel size, `n` the bevel segments (1 = chamfer), `m` the
// segments along the length. Each surface point is a point q on the inner box (the box made smaller by c)
// plus c times a direction d.

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a) => Math.hypot(a[0], a[1], a[2]);
const norm = (a) => {
  const l = len(a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

function beamTriangles({ width, height, length, bevel, segments, lengthSegments }) {
  const c = Math.max(0, Math.min(bevel, width / 2 - 1e-4, height / 2 - 1e-4, length / 2 - 1e-4));
  const n = Math.max(1, Math.round(segments));
  const m = Math.max(1, Math.round(lengthSegments));
  const a = [width / 2 - c, height / 2 - c, length / 2 - c];
  const tris = [];
  const point = (q, d) => [q[0] + c * d[0], q[1] + c * d[1], q[2] + c * d[2]];
  const tri = (p0, p1, p2) => {
    const normal = cross(sub(p1, p0), sub(p2, p0));
    if (len(normal) < 1e-10) return;
    const center = [(p0[0] + p1[0] + p2[0]) / 3, (p0[1] + p1[1] + p2[1]) / 3, (p0[2] + p1[2] + p2[2]) / 3];
    tris.push(dot(normal, center) < 0 ? [p0, p2, p1] : [p0, p1, p2]);
  };
  const quad = (p0, p1, p2, p3) => {
    tri(p0, p1, p2);
    tri(p0, p2, p3);
  };
  const zs = Array.from({ length: m + 1 }, (_, i) => -a[2] + (2 * a[2] * i) / m);

  const along = (k) => (k === 2 ? zs : [-a[k], a[k]]);
  for (const axis of [0, 1, 2]) {
    const [u, v] = [0, 1, 2].filter((k) => k !== axis);
    const vs = along(v);
    for (const s of [-1, 1]) {
      const d = [0, 0, 0];
      d[axis] = s;
      const at = (su, sv) => {
        const q = [0, 0, 0];
        q[axis] = s * a[axis];
        q[u] = su * a[u];
        q[v] = sv;
        return point(q, d);
      };
      for (let z = 0; z < vs.length - 1; z++) quad(at(-1, vs[z]), at(1, vs[z]), at(1, vs[z + 1]), at(-1, vs[z + 1]));
    }
  }

  const dir = (signs, w) => norm([signs[0] * w[0], signs[1] * w[1], signs[2] * w[2]]);
  for (const k of [0, 1, 2]) {
    const [i, j] = [0, 1, 2].filter((x) => x !== k);
    const ks = along(k);
    for (const si of [-1, 1]) {
      for (const sj of [-1, 1]) {
        const signs = [0, 0, 0];
        signs[i] = si;
        signs[j] = sj;
        const at = (step, z) => {
          const q = [0, 0, 0];
          q[i] = si * a[i];
          q[j] = sj * a[j];
          q[k] = z;
          const w = [0, 0, 0];
          w[i] = n - step;
          w[j] = step;
          return point(q, dir(signs, w));
        };
        for (let t = 0; t < n; t++) {
          for (let z = 0; z < ks.length - 1; z++) quad(at(t, ks[z]), at(t + 1, ks[z]), at(t + 1, ks[z + 1]), at(t, ks[z + 1]));
        }
      }
    }
  }

  for (const sx of [-1, 1]) {
    for (const sy of [-1, 1]) {
      for (const sz of [-1, 1]) {
        const q = [sx * a[0], sy * a[1], sz * a[2]];
        const at = (i, j) => point(q, dir([sx, sy, sz], [i, j, n - i - j]));
        for (let i = 0; i < n; i++) {
          for (let j = 0; j < n - i; j++) {
            tri(at(i, j), at(i + 1, j), at(i, j + 1));
            if (i + j < n - 1) tri(at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
          }
        }
      }
    }
  }
  return tris;
}

// Vertex normals for the triangles. `flat`: each triangle keeps its own normal. `smooth`: the average of the
// triangle normals around each point. `weighted`: the same, but each triangle counts with area^power, so
// large faces stay flat and the bevel takes all of the curve (as Blender's Weighted Normal modifier does).
function normals(tris, mode, power = 1) {
  const faceNormal = (t) => norm(cross(sub(t[1], t[0]), sub(t[2], t[0])));
  if (mode === 'flat') return tris.map((t) => [faceNormal(t), faceNormal(t), faceNormal(t)]);
  const key = (p) => p.map((v) => Math.round(v * 1e5)).join(',');
  const sums = new Map();
  for (const t of tris) {
    const raw = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    const area = len(raw) / 2;
    const weight = mode === 'weighted' ? Math.pow(area, power) : 1;
    const f = norm(raw);
    for (const p of t) {
      const s = sums.get(key(p)) || [0, 0, 0];
      sums.set(key(p), [s[0] + f[0] * weight, s[1] + f[1] * weight, s[2] + f[2] * weight]);
    }
  }
  return tris.map((t) => t.map((p) => norm(sums.get(key(p)))));
}

globalThis.BEAM = { beamTriangles, normals };
})();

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

console.log(failed ? `${failed} checks failed` : 'all checks pass');
process.exit(failed ? 1 : 0);

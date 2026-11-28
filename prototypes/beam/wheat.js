(function () {
// One wheat stalk: one geometry for all stalks of a field, and instancing turns, tilts, and scales each copy.
// The stalk is a ring of points at each step along it and a single point at the tip, and it bends toward +x by
// bend × t^bendPower, so the base stays straight and the tip flicks. Without an ear, it keeps its width up to
// tipStart and then narrows to the tip. With an ear, a stem of stemWidth carries an ear over the last
// earLength of the stalk: it widens to earWidth, narrows to its tip, and its rings are alternately wider and
// narrower (earBumps), so the outline suggests grains; an awn (a thin bristle) can go on past the tip.
// A blade has 3 ring points (left edge, middle, right edge), so 2 sides; `fold` pushes the middle out of the
// blade plane. A spike has 3 ring points around its center line, so 3 closed sides. With 1 segment and no
// ear, a blade is 2 triangles and a spike 3.

const add = (a, b, s = 1) => [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a) => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

function random(seed) {
  let a = Math.imul(seed + 1, 2654435761) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const DEFAULT = {
  shape: 'blade', height: 0.45, width: 0.025, tipStart: 0.65, bend: 0.9, bendPower: 3, segments: 4, fold: 0.3, normalUp: 0.7,
  ear: false, stemWidth: 0.01, earLength: 0.25, earWidth: 0.03, earSegments: 4, earBumps: 0.5, awn: 0.03, awnWidth: 0.003,
};

const smoothstep = (a, b, x) => {
  const t = Math.min(Math.max((x - a) / (b - a), 0), 1);
  return t * t * (3 - 2 * t);
};

// The steps along the stalk: t (0 at the root, 1 at the end of the stalk, more for an awn) and the width there.
// The last step is the tip point.
function steps(o) {
  const seg = Math.max(1, Math.round(o.segments));
  if (!o.ear) {
    return Array.from({ length: seg + 1 }, (_, k) => {
      const t = k / seg;
      return { t, w: t <= o.tipStart ? o.width : o.width * Math.max(0, 1 - (t - o.tipStart) / (1 - o.tipStart)) };
    });
  }
  const earStart = 1 - o.earLength;
  const earSeg = Math.max(2, Math.round(o.earSegments));
  const out = Array.from({ length: seg + 1 }, (_, k) => ({ t: (k / seg) * earStart, w: o.stemWidth }));
  for (let j = 1; j <= earSeg; j++) {
    const s = j / earSeg;
    const bump = 1 + 0.25 * o.earBumps * (j % 2 ? 1 : -1);
    const w = (o.stemWidth + (o.earWidth - o.stemWidth) * smoothstep(0, 0.3, s)) * (1 - smoothstep(0.55, 1, s)) * bump;
    out.push({ t: earStart + s * o.earLength, w });
  }
  if (o.awn > 0) {
    out[out.length - 1].w = o.awnWidth;
    out.push({ t: 1 + o.awn / o.height, w: 0 });
  }
  return out;
}

function trianglesPerStalk(o) {
  const rings = steps({ ...DEFAULT, ...o }).length - 1;
  return (o.shape === 'spike' ? 3 : 2) * (2 * rings - 1);
}

// positions: 9 numbers per triangle. along: 0 at the root to 1 at the tip, per vertex. normals: the face
// normal, turned to point up, mixed with straight up by normalUp.
function stalk(options = {}) {
  const o = { ...DEFAULT, ...options };
  const st = steps(o);
  const seg = st.length - 1;
  const up = [0, 1, 0];
  const dir = [1, 0, 0];
  const centers = [[0, 0, 0]];
  const tangents = [];
  for (let k = 0; k < seg; k++) {
    const a = o.bend * Math.pow(Math.min(1, (st[k].t + st[k + 1].t) / 2), o.bendPower);
    const t = add([0, Math.cos(a), 0], dir, Math.sin(a));
    tangents.push(t);
    centers.push(add(centers[k], t, o.height * (st[k + 1].t - st[k].t)));
  }
  const tip = centers[seg];
  const side = norm(cross(up, dir));
  const rings = tangents.map((t, k) => {
    const normal = cross(t, side);
    const w = st[k].w;
    const c = centers[k];
    if (o.shape === 'spike') {
      return [0, 1, 2].map((j) => {
        const a = (j * 2 * Math.PI) / 3;
        return add(add(c, side, (Math.cos(a) * w) / 2), normal, (Math.sin(a) * w) / 2);
      });
    }
    return [add(c, side, -w / 2), add(c, normal, o.fold * w), add(c, side, w / 2)];
  });

  const positions = [];
  const normals = [];
  const along = [];
  const tri = (ps, ts) => {
    let n = norm(cross(sub(ps[1], ps[0]), sub(ps[2], ps[0])));
    if (n[1] < 0) n = n.map((v) => -v);
    n = norm(add(n.map((v) => v * (1 - o.normalUp)), up, o.normalUp));
    for (let v = 0; v < 3; v++) {
      positions.push(...ps[v]);
      normals.push(...n);
      along.push(ts[v]);
    }
  };
  const faces = o.shape === 'spike' ? [[0, 1], [1, 2], [2, 0]] : [[0, 1], [1, 2]];
  for (let k = 0; k < seg; k++) {
    const t0 = Math.min(1, st[k].t);
    const t1 = Math.min(1, st[k + 1].t);
    for (const [a, b] of faces) {
      if (k === seg - 1) {
        tri([rings[k][a], rings[k][b], tip], [t0, t0, 1]);
      } else {
        tri([rings[k][a], rings[k][b], rings[k + 1][b]], [t0, t0, t1]);
        tri([rings[k][a], rings[k + 1][b], rings[k + 1][a]], [t0, t1, t1]);
      }
    }
  }
  return { positions, normals, along, triangles: positions.length / 9 };
}

// A camera-facing ribbon along the same bent center line: 2 vertices per step, both at the center line, with
// the side (-1 or +1) times the half width in rib.x and the distance along the stalk in rib.y. The vertex
// shader pushes each vertex out along cross(tangent, view direction), so the ribbon always shows its full
// width, and the fragment shader paints the stem, the grains, and the awns in (rib.x, rib.y) meters. The
// ribbon is wider than the paint over the ear (half width `wide`), so the grains and awns fit.
function ribbon(options = {}) {
  const o = { ...DEFAULT, ...options };
  const L = o.height;
  const total = L + (o.ear ? o.awn : 0);
  const earStart = o.ear ? (1 - o.earLength) * L - 0.015 : L;
  const seg = Math.max(1, Math.round(o.segments));
  const ys = Array.from({ length: seg + 1 }, (_, k) => (k / seg) * earStart);
  if (o.ear) {
    const earSeg = Math.max(2, Math.round(o.earSegments));
    for (let j = 1; j <= earSeg; j++) ys.push(earStart + (j / earSeg) * (total - earStart));
  }
  const wide = o.earWidth / 2 + o.awn * 0.4 + 0.006;
  const half = (y) => (!o.ear ? o.width / 2 + 0.004 : y >= earStart - 1e-9 ? wide : o.stemWidth / 2 + 0.004);
  const angle = (y) => o.bend * Math.pow(Math.min(1, y / L), o.bendPower);
  const dirAt = (a) => [Math.sin(a), Math.cos(a), 0];
  const centers = [[0, 0, 0]];
  for (let k = 1; k < ys.length; k++) centers.push(add(centers[k - 1], dirAt(angle((ys[k - 1] + ys[k]) / 2)), ys[k] - ys[k - 1]));
  const positions = [];
  const tangents = [];
  const rib = [];
  const normals = [];
  ys.forEach((y, k) => {
    for (const side of [-1, 1]) {
      positions.push(...centers[k]);
      tangents.push(...dirAt(angle(y)));
      rib.push(side * half(y), y);
      normals.push(0, 1, 0);
    }
  });
  const index = [];
  for (let k = 0; k < ys.length - 1; k++) index.push(2 * k, 2 * k + 2, 2 * k + 1, 2 * k + 1, 2 * k + 2, 2 * k + 3);
  return { positions, tangents, rib, normals, index, triangles: index.length / 3 };
}

// Loaf shading, for the loaf body and for the stalks: the field is one mass, a box with rounded top edges
// (half size wheatHalf, top at wheatLoafH; it goes down below the ground, so its bottom face is never the
// nearest face). Every surface takes its normal from that box and its color from its height in the field
// (root, middle, and tip colors), darker deeper inside the mass. With WHEAT_STROKES, the shader also paints
// strands on the surface: tapered strokes that flick at the end, up the sides and along the wind on top.
const fragmentHead = () => /* glsl */ `
varying vec3 vWheat;
uniform vec2 wheatHalf;
uniform vec2 wheatCenter;
uniform float wheatLoafH;
uniform float wheatRound;
uniform float wheatColorH;
uniform vec3 wheatRoot;
uniform vec3 wheatMid;
uniform vec3 wheatTip;
uniform float wheatMidAt;
uniform float wheatDepth;
uniform float wheatNormalBlend;
uniform float wheatStrokes;
uniform float wheatStrokeWidth;
uniform float wheatWind;
uniform float wheatSeed;
${globalThis.GLSL_NOISE}
#ifdef WHEAT_RIBBON
uniform float wheatH;
uniform float wheatEarStart;
uniform float wheatEarW;
uniform float wheatStemW;
uniform float wheatAwnLen;
uniform float wheatAwnW;
uniform float wheatGrains;
uniform float wheatEarOn;
uniform float wheatStrandW;
uniform float wheatTipStart;
uniform vec3 wheatLine;
uniform float wheatLineStrength;
uniform float wheatLineWidth;
varying vec2 vRib;
flat varying float vStalk;
vec2 wheatRot(vec2 v, float a) {
  float c = cos(a);
  float s = sin(a);
  return vec2(c * v.x - s * v.y, s * v.x + c * v.y);
}
// The paint of one ribbon, in meters (x across, y along the stalk). x: coverage, y: shade, z: painted line.
// The grains lie in 2 alternating rows, smaller toward the tip; a higher grain lies on top of a lower one,
// so the first grain from the top that contains the point is the visible one, and its rim is the line.
// The awns go up and out from the upper grains, behind them; the stem goes up into the ear.
vec3 wheatPaint(vec2 r, float seed) {
  float px = max(max(fwidth(r.x), fwidth(r.y)), 1e-5);
  float lw = wheatLineWidth * px;
  if (wheatEarOn < 0.5) {
    float t = r.y / wheatH;
    float w = 0.5 * wheatStrandW * (t <= wheatTipStart ? 1.0 : max(0.0, 1.0 - (t - wheatTipStart) / (1.0 - wheatTipStart)));
    float d = abs(r.x) - w;
    float shade = 1.0 - 0.25 * pow(clamp(abs(r.x) / max(w, 1e-4), 0.0, 1.0), 2.0);
    return vec3(1.0 - smoothstep(-0.5 * px, 0.5 * px, d), shade, smoothstep(-lw - 0.5 * px, -lw + 0.5 * px, d));
  }
  float n = max(wheatGrains, 1.0);
  float grainStep = (wheatH - wheatEarStart) / n;
  float dMin = 1e5;
  vec3 hit = vec3(0.0, 1.0, 1.0);
  bool found = false;
  for (int k = 15; k >= 0; k--) {
    if (float(k) >= n) continue;
    float s = (float(k) + 0.5) / n;
    float side = mod(float(k), 2.0) < 0.5 ? -1.0 : 1.0;
    float size = 1.0 - 0.5 * smoothstep(0.5, 1.0, s);
    vec2 rad = vec2(0.22 * wheatEarW, 1.6 * grainStep) * size;
    vec2 c = vec2(side * 0.16 * wheatEarW * size, wheatEarStart + (float(k) + 0.8) * grainStep);
    vec2 q = wheatRot(r - c, side * 0.22);
    float d = (length(q / rad) - 1.0) * min(rad.x, rad.y);
    dMin = min(dMin, d);
    if (!found && d < 0.0) {
      found = true;
      float shade = 0.86 + 0.26 * clamp(0.5 + 0.5 * q.y / rad.y, 0.0, 1.0) + 0.1 * (hash3(vec3(float(k), seed, 2.1)) - 0.5);
      hit = vec3(1.0, shade, smoothstep(-lw - 0.5 * px, -lw + 0.5 * px, d));
    }
  }
  for (int k = 0; k < 16; k++) {
    if (float(k) >= n) break;
    float s = (float(k) + 0.5) / n;
    if (s < 0.3 || wheatAwnLen <= 0.0) continue;
    float side = mod(float(k), 2.0) < 0.5 ? -1.0 : 1.0;
    float size = 1.0 - 0.5 * smoothstep(0.5, 1.0, s);
    vec2 c = vec2(side * 0.16 * wheatEarW * size, wheatEarStart + (float(k) + 0.8) * grainStep);
    vec2 b = c + wheatRot(vec2(0.0, 0.85 * 1.6 * grainStep * size), -side * 0.22);
    vec2 dir = wheatRot(vec2(0.0, 1.0), -side * (0.25 + 0.2 * hash3(vec3(float(k), seed, 5.7))));
    float len = wheatAwnLen * (0.6 + 0.4 * hash3(vec3(float(k), seed, 3.3)));
    vec2 o = r - b;
    float t = dot(o, dir) / len;
    if (t < 0.0 || t > 1.0) continue;
    float d = abs(dot(o, vec2(-dir.y, dir.x))) - max(0.5 * wheatAwnW * (1.0 - t), 0.35 * px);
    dMin = min(dMin, d);
    if (!found && d < 0.0) {
      found = true;
      hit = vec3(1.0, 0.92, 0.0);
    }
  }
  if (r.y < wheatEarStart + 0.5 * (wheatH - wheatEarStart)) {
    float d = abs(r.x) - 0.5 * wheatStemW;
    dMin = min(dMin, d);
    if (!found && d < 0.0) {
      found = true;
      float shade = 1.0 - 0.25 * pow(clamp(abs(r.x) / (0.5 * wheatStemW), 0.0, 1.0), 2.0);
      hit = vec3(1.0, shade, smoothstep(-lw - 0.5 * px, -lw + 0.5 * px, d));
    }
  }
  hit.x = 1.0 - smoothstep(-0.5 * px, 0.5 * px, dMin);
  return hit;
}
#endif
float wheatSdf(vec3 p) {
  vec3 q = abs(p - vec3(wheatCenter.x, 0.0, wheatCenter.y)) - vec3(wheatHalf.x, wheatLoafH, wheatHalf.y) + wheatRound;
  return length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - wheatRound;
}
vec3 wheatNormal(vec3 p) {
  vec2 e = vec2(0.005, 0.0);
  vec3 n = vec3(wheatSdf(p + e.xyy) - wheatSdf(p - e.xyy), wheatSdf(p + e.yxy) - wheatSdf(p - e.yxy), wheatSdf(p + e.yyx) - wheatSdf(p - e.yyx));
  return length(n) > 1e-6 ? normalize(n) : vec3(0.0, 1.0, 0.0);
}
vec3 wheatGradient(float h) {
  float m = clamp(wheatMidAt, 0.01, 0.99);
  h = clamp(h, 0.0, 1.0);
  return h < m ? mix(wheatRoot, wheatMid, h / m) : mix(wheatMid, wheatTip, (h - m) / (1.0 - m));
}
// x: light stroke coverage, y: dark stroke coverage. One stroke per cell, from a random root point along dir.
vec2 wheatStroke(vec2 p, vec2 cell, float len, vec2 dir, float flick, float px) {
  vec2 res = vec2(0.0);
  vec2 c0 = floor(p / cell);
  for (int i = -1; i <= 1; i++) {
    for (int j = -1; j <= 1; j++) {
      vec2 c = c0 + vec2(float(i), float(j));
      vec3 k = vec3(c, wheatSeed);
      vec2 a = (c + vec2(hash3(k + 0.3), hash3(k + 1.7))) * cell;
      float ang = (hash3(k + 3.1) - 0.5) * 0.7;
      vec2 d = vec2(dir.x * cos(ang) - dir.y * sin(ang), dir.x * sin(ang) + dir.y * cos(ang));
      float l = len * (0.6 + 0.4 * hash3(k + 5.3));
      vec2 o = p - a;
      float t = dot(o, d) / l;
      if (t < 0.0 || t > 1.0) continue;
      float across = dot(o, vec2(-d.y, d.x)) - flick * (hash3(k + 9.1) > 0.5 ? 1.0 : -1.0) * l * t * t * t;
      float hw = wheatStrokeWidth * (1.0 - t * t);
      float cover = 1.0 - smoothstep(hw - 0.5 * px, hw + 0.5 * px, abs(across));
      if (hash3(k + 7.7) > 0.45) res.x = max(res.x, cover); else res.y = max(res.y, cover);
    }
  }
  return res;
}
vec3 wheatColor(vec3 p) {
  vec3 c = wheatGradient(p.y / wheatColorH);
  c *= 1.0 - wheatDepth * smoothstep(0.0, 0.12, -wheatSdf(p));
  c *= 1.0 + 0.12 * (fbm3(p * 3.0 + wheatSeed) - 0.5);
#ifdef WHEAT_STROKES
  float px = max(max(fwidth(p.x), fwidth(p.y)), fwidth(p.z));
  vec3 n = wheatNormal(p);
  vec2 s = n.y > 0.6
    ? wheatStroke(p.xz, vec2(0.03), 0.03, vec2(cos(wheatWind), sin(wheatWind)), 0.3, px)
    : wheatStroke(vec2(abs(n.x) > abs(n.z) ? p.z : p.x, p.y), vec2(0.016, 0.1), 0.1, vec2(0.0, 1.0), 0.4, px);
  c *= 1.0 + wheatStrokes * (0.18 * s.x - 0.3 * s.y);
#endif
  return c;
}`;

// vWheat is the point in the space of the field mesh (after the instance matrix). A ribbon vertex starts at
// the center line and moves out sideways, perpendicular to the stalk and to the direction to the camera (in
// the shadow pass, the light), and then goes back through the inverse instance matrix, because three.js
// applies the instance matrix after this point.
const vertexHead = (ribbon) => 'varying vec3 vWheat;\n' + (ribbon ? 'attribute vec3 wheatTangent;\nattribute vec2 wheatRib;\nvarying vec2 vRib;\nflat varying float vStalk;\n' : '');
const vertexBody = /* glsl */ `
#include <begin_vertex>
#ifdef WHEAT_RIBBON
vec4 wheatC = vec4(transformed, 1.0);
vec3 wheatT = wheatTangent;
#ifdef USE_INSTANCING
wheatC = instanceMatrix * wheatC;
wheatT = mat3(instanceMatrix) * wheatT;
vStalk = float(gl_InstanceID);
#else
vStalk = 0.0;
#endif
vec3 wheatEye = (inverse(modelMatrix) * vec4(cameraPosition, 1.0)).xyz;
vec3 wheatSide = cross(normalize(wheatT), normalize(wheatEye - wheatC.xyz));
float wheatSideLen = length(wheatSide);
wheatSide = wheatSideLen > 1e-3 ? wheatSide / wheatSideLen : vec3(1.0, 0.0, 0.0);
vec4 wheatP = vec4(wheatC.xyz + wheatSide * wheatRib.x, 1.0);
vWheat = wheatP.xyz;
vRib = wheatRib;
#ifdef USE_INSTANCING
transformed = (inverse(instanceMatrix) * wheatP).xyz;
#else
transformed = wheatP.xyz;
#endif
#else
vec4 wheatLocal = vec4(transformed, 1.0);
#ifdef USE_INSTANCING
wheatLocal = instanceMatrix * wheatLocal;
#endif
vWheat = wheatLocal.xyz;
#endif`;

const colorBody = /* glsl */ `
#include <color_fragment>
#ifdef WHEAT_RIBBON
vec3 wheatPainted = wheatPaint(vRib, vStalk);
diffuseColor.rgb *= wheatColor(vWheat) * wheatPainted.y;
diffuseColor.rgb = mix(diffuseColor.rgb, wheatLine, wheatPainted.z * wheatLineStrength);
diffuseColor.a = wheatPainted.x;
#else
diffuseColor.rgb *= wheatColor(vWheat);
#endif`;

const defines = ({ strokes = false, ribbon = false }) => (strokes ? '#define WHEAT_STROKES\n' : '') + (ribbon ? '#define WHEAT_RIBBON\n' : '');

function patch(shader, uniforms, options = {}) {
  Object.assign(shader.uniforms, uniforms);
  shader.vertexShader = defines(options) + vertexHead(options.ribbon) + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
  shader.fragmentShader = defines(options) + fragmentHead() + '\n' + shader.fragmentShader
    .replace('#include <color_fragment>', colorBody)
    .replace('#include <normal_fragment_maps>', '#include <normal_fragment_maps>\nnormal = normalize(mix(normal, normalize((viewMatrix * vec4(wheatNormal(vWheat), 0.0)).xyz), wheatNormalBlend));');
}

// For the shadow pass of the ribbons (a MeshDepthMaterial): the same ribbon, and only the painted pixels.
function patchDepth(shader, uniforms) {
  Object.assign(shader.uniforms, uniforms);
  shader.vertexShader = defines({ ribbon: true }) + vertexHead(true) + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
  shader.fragmentShader = defines({ ribbon: true }) + fragmentHead() + '\n' + shader.fragmentShader
    .replace('#include <alphatest_fragment>', '#include <alphatest_fragment>\nif (wheatPaint(vRib, vStalk).x < 0.5) discard;');
}

globalThis.WHEAT = { DEFAULT, stalk, steps, ribbon, trianglesPerStalk, random, patch, patchDepth };
})();

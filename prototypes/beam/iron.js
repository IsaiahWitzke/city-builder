(function () {
  // Door iron on one quad each, only in the shader: a strap hinge (ironKind 0), a ring handle (1), a D pull
  // handle (2), or a plain bar handle (3). Nail heads are domes (ironNails 0) or outline circles (1). The iron
  // gets soft fbm grain, painted blotches, and a lightness change for each piece (ironSeed), and its lines
  // wobble like the post-process outline.
  // The quad lies in its object x/y plane, facing +z, with object x and y in meters. The shape comes from a
  // signed distance d (negative inside). The shader draws a bevel (normal tilt and painted light near the
  // edge), nail heads as small domes, its own outline, and a soft painted shadow, and discards the rest.
  // ironFlip is -1 for a quad turned by 180 degrees, so the light and shadow directions stay the same.
  const vertexHead = /* glsl */ `
varying vec3 vIron;
varying vec3 vIronX;
varying vec3 vIronY;
`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vIron = position;
vIronX = normalize(normalMatrix * vec3(1.0, 0.0, 0.0));
vIronY = normalize(normalMatrix * vec3(0.0, 1.0, 0.0));`;

  const fragmentHead = /* glsl */ `
varying vec3 vIron;
varying vec3 vIronX;
varying vec3 vIronY;
uniform float ironKind;
uniform float ironLength;
uniform float ironWidth;
uniform float ironTip;
uniform float ironFlip;
uniform vec3 ironColor;
uniform vec3 ironLineColor;
uniform float ironLineWidth;
uniform float ironLines;
uniform float ironShadow;
uniform float ironLineWobble;
uniform float ironLineScale;
uniform float ironNails;
uniform float ironNailLine;
uniform float ironNailWobble;
uniform float ironNoise;
uniform float ironNoiseScale;
uniform float ironBlotch;
uniform float ironSeed;
${globalThis.GLSL_NOISE}
vec2 ironGrad;
float ironRim = 0.0;
vec2 ironDome = vec2(0.0);
float ironOnDome = 0.0;

float ironBox(vec2 p, vec2 b) {
  vec2 d = abs(p) - b;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}
float ironTri(vec2 p, vec2 p0, vec2 p1, vec2 p2) {
  vec2 e0 = p1 - p0, e1 = p2 - p1, e2 = p0 - p2;
  vec2 v0 = p - p0, v1 = p - p1, v2 = p - p2;
  vec2 pq0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
  vec2 pq1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
  vec2 pq2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
  float s = sign(e0.x * e2.y - e0.y * e2.x);
  vec2 d = min(min(vec2(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)), vec2(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x))),
               vec2(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}
// A trapezoid along y, with half width r1 at y = -he and r2 at y = +he.
float ironTrapezoid(vec2 p, float r1, float r2, float he) {
  vec2 k1 = vec2(r2, he);
  vec2 k2 = vec2(r2 - r1, 2.0 * he);
  p.x = abs(p.x);
  vec2 ca = vec2(p.x - min(p.x, p.y < 0.0 ? r1 : r2), abs(p.y) - he);
  vec2 cb = p - k1 + k2 * clamp(dot(k1 - p, k2) / dot(k2, k2), 0.0, 1.0);
  float s = (cb.x < 0.0 && ca.y < 0.0) ? -1.0 : 1.0;
  return s * sqrt(min(dot(ca, ca), dot(cb, cb)));
}
float ironNeck() {
  return ironTip > 0.5 ? ironLength - 1.4 * ironWidth : ironLength - 0.75 * ironWidth;
}
// The strap narrows from the hinge edge to the neck, then ends in a round disc (ironTip 0) or a spear point
// (ironTip 1). A flat strap (ironTip 2) narrows the same way along its full length, as a slight trapezoid,
// and has a square end with small rounded corners.
// The knuckle is a short, rounded bar across the hinge edge.
float ironStrap(vec2 p) {
  float knuckle = ironBox(p - vec2(-0.004, 0.0), vec2(0.01, 0.62 * ironWidth)) - 0.003;
  if (ironTip > 1.5) {
    float r = 0.004;
    float he = 0.5 * ironLength;
    return min(ironTrapezoid(vec2(p.y, p.x - he), 0.5 * ironWidth - r, 0.36 * ironWidth - r, he - r) - r, knuckle);
  }
  float neck = ironNeck();
  float half_ = mix(0.5 * ironWidth, 0.36 * ironWidth, clamp(p.x / neck, 0.0, 1.0));
  float bar = max(abs(p.y) - half_, max(-p.x, p.x - neck));
  float tip = ironTip > 0.5
    ? ironTri(p, vec2(neck - 0.25 * ironWidth, -0.75 * ironWidth), vec2(ironLength, 0.0), vec2(neck - 0.25 * ironWidth, 0.75 * ironWidth))
    : length(p - vec2(neck, 0.0)) - 0.75 * ironWidth;
  return min(min(bar, tip), knuckle);
}
// The ring handle: a round back plate, and a ring that hangs from a pin at the plate center.
float ironPlate(vec2 p) { return length(p) - 0.038; }
float ironRing(vec2 p) { return abs(length(p - vec2(0.0, -0.05)) - 0.05) - 0.008; }
// The D pull handle, seen from the front: a vertical round grip between 2 small mounting plates. The grip
// stands out from the door, so it is drawn on top of the plates and casts a longer shadow.
const float pullHalf = 0.1;
float ironGrip(vec2 p) {
  return length(vec2(p.x, max(abs(p.y) - pullHalf, 0.0))) - 0.009;
}
float ironPullPlates(vec2 p) {
  return ironBox(vec2(p.x, abs(p.y) - pullHalf - 0.012), vec2(0.011, 0.017)) - 0.006;
}
// The plain bar handle: a rectangle with slightly rounded corners and no other detail.
float ironBar(vec2 p) {
  return ironBox(p, vec2(0.011 - 0.003, pullHalf - 0.003)) - 0.003;
}
bool ironIsPull() { return ironKind > 1.5 && ironKind < 2.5; }
float ironShape(vec2 p) {
  if (ironKind > 2.5) return ironBar(p);
  if (ironIsPull()) return min(ironGrip(p), ironPullPlates(p));
  return ironKind < 0.5 ? ironStrap(p) : min(ironPlate(p), ironRing(p));
}
// The shape that gives the bevel: on the pull grip, the grip itself, so it reads round on top of the plates.
float ironBevelShape(vec2 p) {
  if (ironIsPull() && ironGrip(p) < 0.0) return ironGrip(p);
  return ironShape(p);
}
// The nearest nail head (strap, pull plates) or the pin (ring): xy is the offset from its center, z its
// radius. The bar has none.
vec3 ironNail(vec2 p) {
  if (ironKind > 2.5) return vec3(1e3, 1e3, 1.0);
  if (ironIsPull()) return vec3(p.x, abs(p.y) - pullHalf - 0.02, 0.0065);
  if (ironKind > 0.5) return vec3(p, 0.011);
  float tipAt = ironTip > 1.5 ? ironLength - 0.025 : ironTip > 0.5 ? ironLength - 0.9 * ironWidth : ironNeck();
  vec3 best = vec3(1e5, 1e5, 0.0095);
  for (int i = 0; i < 5; i++) {
    float f = i == 0 ? 0.06 : i == 1 ? 0.3 : i == 2 ? 0.55 : 0.8;
    float x = i < 4 ? f * (tipAt - 0.04) + 0.03 : tipAt;
    vec2 o = p - vec2(x, 0.0);
    if (dot(o, o) < dot(best.xy, best.xy)) best.xy = o;
  }
  return best;
}
vec4 ironSurface() {
  vec2 p = vIron.xy;
  float px = max(fwidth(p.x), fwidth(p.y));
  vec2 light = ironFlip * normalize(vec2(0.5, 0.85));
  float d = ironShape(p);
  float db = ironBevelShape(p);
  vec2 e = vec2(0.0005, 0.0);
  ironGrad = vec2(ironBevelShape(p + e.xy) - ironBevelShape(p - e.xy), ironBevelShape(p + e.yx) - ironBevelShape(p - e.yx)) / (2.0 * e.x);
  ironRim = 1.0 - smoothstep(0.0, 0.006, -db);
  vec3 c = ironColor * (1.0 + 0.35 * ironRim * dot(ironGrad, light));
  float grain = fbm3(vec3(p * ironNoiseScale, ironSeed * 7.0)) - 0.5;
  float n = fbm3(vec3(p * ironNoiseScale * 0.6, ironSeed * 3.0 + 11.0));
  float blotch = smoothstep(0.55, 0.62, n) - 0.8 * (1.0 - smoothstep(0.38, 0.45, n));
  float piece = 0.08 * (2.0 * hash3(vec3(ironSeed, 1.3, 2.7)) - 1.0);
  c *= 1.0 + piece + grain * ironNoise + blotch * ironBlotch;
  vec3 nail = ironNail(p);
  float onNail = ironNails > 0.5 ? 0.0 : 1.0 - smoothstep(nail.z - 0.5 * px, nail.z + 0.5 * px, length(nail.xy));
  ironDome = nail.xy / nail.z;
  ironOnDome = onNail;
  c *= mix(1.0, 1.0 + 0.45 * dot(ironDome, light) - 0.15 * dot(ironDome, ironDome), onNail);
  float lineDist = abs(d);
  if (ironIsPull()) lineDist = min(ironGrip(p) > 0.0 ? abs(ironPullPlates(p)) : 1e5, abs(ironGrip(p)));
  else if (ironKind > 0.5 && ironKind < 1.5) lineDist = min(ironRing(p) > 0.0 ? abs(ironPlate(p)) : 1e5, abs(ironRing(p)));
  float wobble = max(0.2, 1.0 + ironLineWobble * (2.0 * noise3(vec3(p * ironLineScale, ironSeed)) - 1.0));
  float lw = ironLines > 0.5 ? ironLineWidth * wobble : 0.0;
  float line = 1.0 - smoothstep(0.5 * lw - 0.75, 0.5 * lw + 0.75, lineDist / px);
  if (ironNails > 0.5 && d < 0.0) {
    // Hand-drawn nail circles: noise around each circle (its own seed from the nail center) moves the
    // center a little and changes the radius and the line width along the ring.
    vec2 center = p - nail.xy;
    vec3 k = vec3(center * 97.0, ironSeed);
    vec2 o = nail.xy - ironNailWobble * 0.4 * nail.z * (2.0 * vec2(hash3(k + 1.7), hash3(k + 4.1)) - 1.0);
    vec2 around = o / max(length(o), 1e-5);
    float r = nail.z * (1.0 + ironNailWobble * (2.0 * noise3(vec3(around * 1.4, 0.0) + k) - 1.0));
    float nw = max(lw * ironNailLine, 0.25 * nail.z / px) * max(0.3, 1.0 + 1.5 * ironNailWobble * (2.0 * noise3(vec3(around * 1.8, 3.0) + k) - 1.0));
    line = max(line, 1.0 - smoothstep(0.5 * nw - 0.75, 0.5 * nw + 0.75, abs(length(o) - r) / px));
  }
  c = mix(c, ironLineColor, line * ironLines);
  float grow = 0.5 * lw * px;
  float inside = 1.0 - smoothstep(grow - 0.5 * px, grow + 0.5 * px, d);
  vec2 offset = ironFlip * vec2(-0.004, -0.007);
  float caster = ironKind > 2.5 ? ironBar(p - 2.5 * offset)
    : ironIsPull() ? min(ironPullPlates(p - offset), ironGrip(p - 2.5 * offset)) : ironShape(p - offset);
  float shade = ironShadow * (1.0 - smoothstep(-0.003, 0.006, caster));
  float alpha = inside + shade * (1.0 - inside);
  return vec4(alpha > 0.0 ? c * inside / alpha : c, alpha);
}
`;
  const colorBody = /* glsl */ `
#include <color_fragment>
vec4 ironOut = ironSurface();
if (ironOut.a < 0.002) discard;
diffuseColor = vec4(ironOut.rgb, ironOut.a);`;
  const normalBody = /* glsl */ `
#include <normal_fragment_maps>
normal = normalize(normal + (ironGrad.x * vIronX + ironGrad.y * vIronY) * ironRim * 0.8
  + (ironDome.x * vIronX + ironDome.y * vIronY) * 0.8 * ironOnDome);`;

  globalThis.IRON = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader
        .replace('#include <color_fragment>', colorBody)
        .replace('#include <normal_fragment_maps>', normalBody);
    },
  };
})();

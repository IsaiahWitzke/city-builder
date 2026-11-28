(function () {
  // Painted wood. Layer 1: large, soft smears along the grain (object z), from noise on the object position,
  // stretched along z and a little warped, with a soft threshold for a light and a dark color. Layer 2: thin
  // dark strokes along the grain. Planks (optional): the surface is split into boards across object x, and
  // each board gets its own wood pattern, edges, seam, and a small normal tilt.
  // With ROOF_FRAME, the slab frame comes from attributes (a town roof in world space; see slate.js).
  const ROOF_ATTRIBUTES = 'attribute vec3 roofP;\nattribute vec3 roofU;\nattribute vec3 roofV;\nattribute vec3 roofN;\nattribute float roofTop;';
  const vertexHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vTiltAxis;
#ifdef ROOF_FRAME
${ROOF_ATTRIBUTES}
#endif`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vObject = position;
vObjectNormal = normal;
vTiltAxis = normalize(normalMatrix * vec3(1.0, 0.0, 0.0));
#ifdef ROOF_FRAME
vObject = roofP;
vObjectNormal = vec3(0.0, roofTop, 0.0);
vTiltAxis = normalize(normalMatrix * roofV);
#endif`;

  const fragmentHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vTiltAxis;
uniform vec3 woodBase;
uniform vec3 woodLight;
uniform vec3 woodDark;
uniform float woodScale;
uniform float woodStretch;
uniform float woodLightAmount;
uniform float woodDarkAmount;
uniform float woodSoftness;
uniform float woodWarp;
uniform float woodSeed;
uniform float woodStrength;
uniform float grainOn;
uniform vec3 grainColor;
uniform float grainStrength;
uniform vec2 grainCell;
uniform float grainDensity;
uniform float grainLength;
uniform float grainWidth;
uniform float grainTaper;
uniform float grainBend;
uniform float grainAngle;
uniform float grainSoftness;
uniform float grainSeed;
uniform vec2 beamHalf;
uniform vec3 woodOffset;
uniform float plankOn;
uniform float plankWidth;
uniform float plankSeam;
uniform vec3 plankSeamColor;
uniform float plankVariation;
uniform float plankEdgeLight;
uniform float plankEdgeDark;
uniform float plankEdgeSize;
uniform float plankCurve;
uniform float plankWarp;
uniform float plankLightChance;
uniform float plankLightAmount;
${globalThis.GLSL_NOISE}
vec3 woodColor(vec3 p) {
  vec3 q = p * woodScale;
  q.z /= woodStretch;
  q += woodSeed * vec3(17.13, 31.71, 7.37);
  vec3 bend = vec3(fbm3(q + vec3(1.7, 9.2, 0.0)), fbm3(q + vec3(8.3, 2.8, 0.0)), fbm3(q + vec3(5.1, 4.4, 0.0))) - 0.5;
  q += woodWarp * bend;
  float light = smoothstep(-woodSoftness, woodSoftness, fbm3(q) - (0.75 - 0.4 * woodLightAmount));
  float dark = smoothstep(-woodSoftness, woodSoftness, fbm3(q + vec3(41.0, 13.0, 5.0)) - (0.75 - 0.4 * woodDarkAmount));
  vec3 c = mix(woodBase, woodDark, dark * woodStrength);
  return mix(c, woodLight, light * woodStrength);
}
// The distance around the beam cross-section (half sizes beamHalf), starting at the corner (+x, -y), so
// strokes continue from one side to the next.
float perimeter(vec2 p) {
  vec2 h = beamHalf;
  if (abs(p.x) / h.x >= abs(p.y) / h.y) {
    return p.x > 0.0 ? p.y + h.y : 3.0 * h.y + 2.0 * h.x - p.y;
  }
  return p.y > 0.0 ? 2.0 * h.y + h.x - p.x : 4.0 * h.y + 3.0 * h.x + p.x;
}
// Thin strokes along the grain: each cell holds at most one stroke with a random position, length, width,
// tilt, and bend. Its width is largest in the middle and goes to 0 at both ends.
float grainMask(vec2 uv) {
  vec2 cell = floor(uv / grainCell);
  float mask = 0.0;
  for (int i = -1; i <= 1; i++) {
    for (int j = -1; j <= 1; j++) {
      vec2 c = cell + vec2(float(i), float(j));
      vec3 k = vec3(c, grainSeed * 7.31);
      if (hash3(k) > grainDensity) continue;
      vec2 center = (c + vec2(hash3(k + 1.1), hash3(k + 2.3))) * grainCell;
      float len = grainLength * mix(0.6, 1.4, hash3(k + 3.7));
      float halfWidth = grainWidth * mix(0.5, 1.2, hash3(k + 4.9));
      float angle = grainAngle * (2.0 * hash3(k + 6.1) - 1.0);
      float bend = grainBend * (2.0 * hash3(k + 7.3) - 1.0);
      vec2 d = uv - center;
      float x = cos(angle) * d.x + sin(angle) * d.y;
      float y = -sin(angle) * d.x + cos(angle) * d.y;
      float t = x / (0.5 * len);
      if (abs(t) >= 1.0) continue;
      y -= bend * halfWidth * 4.0 * (t * t - 0.33);
      float w = halfWidth * pow(1.0 - t * t, grainTaper);
      mask = max(mask, smoothstep(grainSoftness, -grainSoftness, abs(y) - w));
    }
  }
  return mask;
}
vec3 grainLayer(vec3 color, vec3 p, vec3 n) {
  if (grainOn < 0.5) return color;
  float side = 1.0 - smoothstep(0.5, 0.8, abs(n.z));
  float m = grainMask(vec2(p.z + woodOffset.z, perimeter(p.xy))) * side;
  return mix(color, grainColor, m * grainStrength);
}
// The board number and the distance from the upper edge of the board (object x points down the slope).
vec2 plankAt(vec3 p) {
  float s = (p.x + beamHalf.x) / plankWidth;
  return vec2(floor(s), fract(s) * plankWidth);
}
vec3 woodSurface(vec3 p, vec3 n) {
  if (plankOn < 0.5) return grainLayer(woodColor(p + woodOffset), p, n);
  vec2 b = plankAt(p);
  float id = b.x;
  float across = b.y;
  vec3 c = woodColor(p + woodOffset + id * vec3(3.17, 5.31, 1.93));
  if (grainOn > 0.5) c = mix(c, grainColor, grainMask(vec2(p.z + woodOffset.z + id * 1.37, across + id * 0.731)) * grainStrength);
  // The board key includes the mesh offset, so each panel gets its own order of light and dark boards.
  vec3 boardKey = vec3(id + woodOffset.x * 0.37, 3.3 + woodOffset.y * 0.21, woodSeed);
  c *= 1.0 + plankVariation * (2.0 * hash3(boardKey) - 1.0);
  if (hash3(boardKey + 7.7) < plankLightChance) c = c * (1.0 + plankLightAmount) + 0.02 * plankLightAmount;
  float halfSeam = 0.5 * plankSeam;
  float upper = 1.0 - smoothstep(halfSeam, halfSeam + plankEdgeSize, across);
  float lower = smoothstep(plankWidth - halfSeam - 3.0 * plankEdgeSize, plankWidth - halfSeam, across);
  c = mix(c, c * 1.3 + 0.01, upper * plankEdgeLight);
  c = mix(c, c * 0.65, lower * plankEdgeDark);
  float edge = min(across, plankWidth - across);
  float aa = fwidth(p.x);
  return mix(c, plankSeamColor, 1.0 - smoothstep(halfSeam - aa, halfSeam + aa, edge));
}
// Each board on the top face bends a little across its width (curve) and leans a random amount (warp).
vec3 plankNormal(vec3 normal) {
  if (plankOn < 0.5 || abs(normalize(vObjectNormal).y) < 0.5) return normal;
  vec2 b = plankAt(vObject);
  float tilt = plankCurve * (1.0 - 2.0 * b.y / plankWidth) + plankWarp * (2.0 * hash3(vec3(b.x, 9.1, woodSeed)) - 1.0);
  return normalize(normal - vTiltAxis * tilt);
}`;
  const fragmentBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = woodSurface(vObject, normalize(vObjectNormal));`;
  const normalBody = /* glsl */ `
#include <normal_fragment_maps>
normal = plankNormal(normal);`;

  globalThis.WOOD = {
    ROOF_ATTRIBUTES,
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader.replace('#include <color_fragment>', fragmentBody).replace('#include <normal_fragment_maps>', normalBody);
    },
  };
})();

(function () {
  // Painted lime plaster on flat panels in the wall plane (object x across, object y up). Soft blotches,
  // faint vertical smudges, and a painted shadow along the panel edges. Each vertex carries its distance to
  // up to 6 panel edges (edgeA, edgeB), already divided by a factor for the edge type, so the shadow is
  // exact for any convex panel and needs no per-panel settings.
  const vertexHead = /* glsl */ `
attribute vec3 edgeA;
attribute vec3 edgeB;
varying vec3 vObject;
varying vec3 vEdgeA;
varying vec3 vEdgeB;`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vObject = position;
vEdgeA = edgeA;
vEdgeB = edgeB;`;

  const fragmentHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vEdgeA;
varying vec3 vEdgeB;
uniform vec3 plasterBase;
uniform vec3 plasterLight;
uniform vec3 plasterDark;
uniform float plasterStrength;
uniform float plasterScale;
uniform float plasterLightAmount;
uniform float plasterDarkAmount;
uniform float plasterSoftness;
uniform float plasterWarp;
uniform float plasterStreak;
uniform float plasterStreakScale;
uniform float plasterStreakStretch;
uniform vec3 plasterEdgeColor;
uniform float plasterEdge;
uniform float plasterEdgeSize;
uniform float plasterSeed;
uniform vec2 plasterOffset;
${globalThis.GLSL_NOISE}
float edgeShade(float d, float size) {
  return 1.0 - smoothstep(0.0, size, d);
}
vec3 plasterColor(vec3 p) {
  vec3 seed = plasterSeed * vec3(13.7, 7.1, 29.3) + vec3(plasterOffset, 0.0);
  vec3 q = vec3(p.x, p.y, 0.0) * plasterScale + seed;
  q += plasterWarp * (vec3(fbm3(q + vec3(2.1, 8.4, 0.0)), fbm3(q + vec3(6.7, 1.3, 0.0)), 0.0) - 0.5);
  float light = smoothstep(-plasterSoftness, plasterSoftness, fbm3(q) - (0.75 - 0.4 * plasterLightAmount));
  float dark = smoothstep(-plasterSoftness, plasterSoftness, fbm3(q + vec3(37.0, 11.0, 0.0)) - (0.75 - 0.4 * plasterDarkAmount));
  vec3 c = mix(plasterBase, plasterDark, dark * plasterStrength);
  c = mix(c, plasterLight, light * plasterStrength);

  float streak = fbm3(vec3(p.x * plasterStreakScale, p.y * plasterStreakScale / plasterStreakStretch, 0.0) + seed * 0.5) - 0.5;
  c *= 1.0 + streak * plasterStreak;

  float jitter = (fbm3(vec3(p.x, p.y, 0.0) * 9.0 + seed) - 0.5) * plasterEdgeSize;
  float d = min(min(min(vEdgeA.x, vEdgeA.y), min(vEdgeA.z, vEdgeB.x)), min(vEdgeB.y, vEdgeB.z));
  float shade = edgeShade(d + jitter, plasterEdgeSize);
  return mix(c, plasterEdgeColor, shade * plasterEdge);
}`;
  const fragmentBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = plasterColor(vObject);`;

  globalThis.PLASTER = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader.replace('#include <color_fragment>', fragmentBody);
    },
  };
})();

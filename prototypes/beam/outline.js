(function () {
  const noise = globalThis.GLSL_NOISE;

  // Post-process: a line where depth or normal changes quickly. Noise moves the sample position first, so
  // the lines wiggle.
  const postVertex = /* glsl */ `
varying vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

  const postFragment = /* glsl */ `
#include <packing>
uniform sampler2D tDiffuse;
uniform sampler2D tNormal;
uniform sampler2D tDepth;
uniform vec2 resolution;
uniform float lineWidth;
uniform float wobble;
uniform float scale;
uniform float time;
uniform float creaseThreshold;
uniform float depthThreshold;
uniform float cameraNear;
uniform float cameraFar;
uniform vec3 lineColor;
uniform mat4 cameraProjectionInverse;
uniform mat4 cameraWorld;
uniform float worldSpace;
uniform vec2 lineFade;
varying vec2 vUv;
${noise}
vec3 worldAt(vec2 uv, float depth) {
  vec4 view = cameraProjectionInverse * vec4(uv * 2.0 - 1.0, depth * 2.0 - 1.0, 1.0);
  return (cameraWorld * vec4(view.xyz / view.w, 1.0)).xyz;
}
// The noise input: the world position of the nearest surface around the pixel, so a line takes its wobble
// from the object in front and not from the ground behind it. Or the screen position, for comparison.
vec3 noiseSeed() {
  if (worldSpace < 0.5) return vec3(vUv * resolution / 400.0 * scale, 0.0);
  vec2 px = lineWidth / resolution;
  vec2 best = vUv;
  float nearest = texture2D(tDepth, vUv).x;
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.7853982;
    vec2 uv = vUv + vec2(cos(a), sin(a)) * px;
    float d = texture2D(tDepth, uv).x;
    if (d < nearest) {
      nearest = d;
      best = uv;
    }
  }
  return worldAt(best, nearest) * scale;
}
float depthAt(vec2 uv) {
  return -perspectiveDepthToViewZ(texture2D(tDepth, uv).x, cameraNear, cameraFar);
}
// A surface with alpha 0 in the normal pass (the wheat) draws no lines, but still hides the lines behind it:
// an edge counts only if its nearer side has alpha 1.
float edge(vec2 uv, float width) {
  vec2 px = width * 0.5 / resolution;
  float d0 = depthAt(uv);
  vec4 s0 = texture2D(tNormal, uv);
  vec3 n0 = s0.xyz * 2.0 - 1.0;
  float e = 0.0;
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.7853982;
    vec2 o = vec2(cos(a), sin(a)) * px;
    float d = depthAt(uv + o);
    vec4 s = texture2D(tNormal, uv + o);
    vec3 n = s.xyz * 2.0 - 1.0;
    float fade = (1.0 - smoothstep(lineFade.x, lineFade.y, min(d, d0))) * step(0.5, d < d0 ? s.a : s0.a);
    e = max(e, fade * smoothstep(depthThreshold, depthThreshold * 1.5, abs(d - d0) / min(d, d0)));
    e = max(e, fade * smoothstep(creaseThreshold, creaseThreshold * 1.3, 1.0 - dot(n, n0)));
  }
  return e;
}
void main() {
  vec3 seed = noiseSeed() + vec3(0.0, 0.0, time);
  vec2 warp = vec2(noise3(seed), noise3(seed + vec3(31.7, 0.0, 0.0))) - 0.5;
  vec2 uv = vUv + warp * wobble * lineWidth * 2.0 / resolution;
  float width = lineWidth * max(0.2, 1.0 + wobble * (2.0 * noise3(seed * 0.7 + vec3(7.1)) - 1.0));
  float e = edge(uv, width);
  vec4 c = texture2D(tDiffuse, vUv);
  gl_FragColor = vec4(mix(c.rgb, lineColor, e), c.a);
}`;

  globalThis.OUTLINE = { postVertex, postFragment };
})();

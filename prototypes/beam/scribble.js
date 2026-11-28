(function () {
// A flat field block, painted in the shader: a flat top with a soft mottle and scattered ink marks (loops, fans of
// 3 to 5 strokes from one foot, single ticks, and groups of 2 or 3 ticks), and darker sides with vertical streaks.
// The sides can have a lip: a band of the top color (darker) along the top edge, with a wavy lower edge and an ink
// line, like turf over soil. The marks are tiny standing tufts seen from the side, so each one is drawn in a frame
// that is upright on the screen: x along the screen right, y along the ground away from the camera (which goes up
// on the screen), times sin(view elevation) to undo the foreshortening. So a mark keeps its shape and stands upright
// from any camera angle. The mark grid, the mottle, and the cluster mask use world x and z, so blocks that touch
// show one continuous surface. The cluster mask (large-scale noise) gathers the marks in patches with calm areas
// between them. A second, much larger noise makes soft patches a little lighter and warmer or darker (big). The marks
// fade out when they get small on the screen (scribbleFade: gone and full mark height in pixels), so a far view shows
// only the color fields.
//
// The top can also have big tufts (scribbleTufts: the share of 2 m cells with one; 3 kinds: a wide fan, a tight
// spiky clump, and a drooping clump, each of 5 to 10 blades), pebbles drawn as ink outlines only (scribblePebbles),
// and small flat leaves in 3 shades between scribbleLeaf1 and scribbleLeaf2 with an ink outline (scribbleLeaves). These
// fade out only when they get tiny on the screen, not with scribbleFade. The leaves also lie on the paths.
//
// With SCRIBBLE_PATH, the top also has dirt paths: pathField is a distance field to the path edge (paths.js) over
// pathBounds (x0, z0, x1, z1), and fbm noise moves the edge (pathAmount). Inside: the dirt color with a mottle, track
// strokes, and pebbles drawn as ink outlines only; grass marks only grow from feet outside the path; the edge gets an
// ink line in the outline color and width, with the outline wobble, a darker grass band outside it (pathShade), and
// the outline fade. The tracks lie on 2 levels of the distance field, so they run along the path (each level gives a
// pair, one near each edge, like wheel ruts); noise breaks them into brush strokes with tapered ends and an ink outline.
// Where the blurred field is flat (the middle of a narrow branch) its level lines make blobs, so no tracks there.
const fragmentHead = () => /* glsl */ `
varying vec3 vScribbleP;
varying vec3 vScribbleN;
varying vec3 vScribbleW;
uniform vec3 scribbleTop;
uniform vec3 scribbleSide;
uniform vec3 scribbleInk;
uniform float scribbleCell;
uniform float scribbleDensity;
uniform float scribbleHeight;
uniform float scribbleInkWidth;
uniform float scribbleWobble;
uniform float scribbleLoops;
uniform float scribbleFan;
uniform float scribbleLip;
uniform float scribbleBlockH;
uniform float scribbleMottle;
uniform float scribbleSeed;
uniform float scribbleInkAmount;
uniform float scribbleCluster;
uniform float scribbleClusterScale;
uniform float scribbleBig;
uniform float scribbleBigScale;
uniform vec2 scribbleFade;
uniform float scribbleTufts;
uniform float scribbleTuftHeight;
uniform float scribblePebbles;
uniform float scribbleLeaves;
uniform vec3 scribbleLeaf1;
uniform vec3 scribbleLeaf2;
uniform vec3 scribblePebbleInk;
${globalThis.GLSL_NOISE}
// The signed distance to the nearest pebble: an ellipse in some cells of a grid with cells of side cell (meters).
float scribblePebbleD(vec2 g, float cell, float density, float seed) {
  vec2 c0 = floor(g / cell);
  float d = 1e5;
  for (int i = -1; i <= 1; i++) {
    for (int j = -1; j <= 1; j++) {
      vec2 cl = c0 + vec2(float(i), float(j));
      vec3 k = vec3(cl, seed);
      if (hash3(k) > density) continue;
      vec2 o = g - (cl + 0.2 + 0.6 * vec2(hash3(k + 1.1), hash3(k + 2.3))) * cell;
      vec2 rad = vec2(0.022 + 0.025 * hash3(k + 3.7), 0.016 + 0.014 * hash3(k + 4.9));
      float a = hash3(k + 5.3) * 6.283;
      o = vec2(cos(a) * o.x - sin(a) * o.y, sin(a) * o.x + cos(a) * o.y);
      d = min(d, (length(o / rad) - 1.0) * min(rad.x, rad.y));
    }
  }
  return d;
}
#ifdef SCRIBBLE_PATH
uniform sampler2D pathField;
uniform vec4 pathBounds;
uniform float pathAmount;
uniform float pathScale;
uniform vec3 pathDirt;
uniform vec3 pathInk;
uniform vec3 pathTrack;
uniform float pathTracks;
uniform float pathTrackWidth;
uniform float pathMottle;
uniform float pathPebbles;
uniform float pathFoot;
uniform vec3 pathLineColor;
uniform float pathLineWidth;
uniform float pathLineWobble;
uniform float pathLineScale;
uniform vec2 pathLineFade;
uniform float pathShade;
uniform float pathShadeWidth;
float pathEdge(vec2 g) {
  vec2 uv = (g - pathBounds.xy) / (pathBounds.zw - pathBounds.xy);
  return texture2D(pathField, uv).r + pathAmount * (2.0 * fbm3(vec3(g * pathScale, 5.7)) - 1.0);
}
vec3 scribblePathLine(vec3 c, float pe, float pepx) {
  if (pathLineWidth <= 0.0) return c;
  float w = pathLineWidth * max(0.2, 1.0 + pathLineWobble * (2.0 * noise3(vScribbleW * pathLineScale * 0.7 + vec3(7.1)) - 1.0));
  float line = 1.0 - smoothstep(0.5 * w - 0.75, 0.5 * w + 0.75, abs(pe) / pepx);
  line *= 1.0 - smoothstep(pathLineFade.x, pathLineFade.y, length(cameraPosition - vScribbleW));
  return mix(c, pathLineColor, line);
}
#else
vec3 scribblePathLine(vec3 c, float pe, float pepx) { return c; }
#endif
float scribbleSeg(vec2 q, vec2 a, vec2 b, float w0, float w1) {
  vec2 ba = b - a;
  float t = clamp(dot(q - a, ba) / dot(ba, ba), 0.0, 1.0);
  return length(q - a - ba * t) - mix(w0, w1, t);
}
// One mark in its upright frame (origin at its foot). Returns the signed distance to the ink.
float scribbleMark(vec2 q, vec3 k) {
  float h = scribbleHeight * (0.7 + 0.6 * hash3(k + 1.3));
  float w = scribbleInkWidth;
  q.x += scribbleWobble * h * (noise3(vec3(q.y * 60.0, k.x * 3.1, k.y * 1.7)) - 0.5);
  float kind = hash3(k + 2.9);
  if (kind < scribbleLoops) {
    vec2 rad = vec2(0.15 + 0.08 * hash3(k + 3.7), 0.5) * h;
    float tilt = (hash3(k + 4.1) - 0.5) * 0.4;
    vec2 d = q - vec2(0.0, rad.y);
    d = vec2(cos(tilt) * d.x - sin(tilt) * d.y, sin(tilt) * d.x + cos(tilt) * d.y);
    float e = (length(d / rad) - 1.0) * min(rad.x, rad.y);
    return abs(e) - w * (1.0 - 0.4 * clamp(d.y / rad.y, 0.0, 1.0));
  }
  float d = 1e5;
  if (kind < scribbleLoops + scribbleFan) {
    float n = 3.0 + floor(3.0 * hash3(k + 4.7));
    for (int i = 0; i < 5; i++) {
      if (float(i) >= n) break;
      vec3 ki = k + float(i) * 5.3;
      float f = float(i) / (n - 1.0) - 0.5;
      float ang = f * 1.1 + (hash3(ki + 6.7) - 0.5) * 0.25;
      float hi = h * (0.55 + 0.45 * hash3(ki + 7.9)) * (1.0 - 0.35 * abs(f));
      vec2 m = vec2(sin(ang), cos(ang)) * 0.5 * hi;
      float ang2 = ang * 1.6;
      vec2 b = m + vec2(sin(ang2), cos(ang2)) * 0.5 * hi;
      d = min(d, min(scribbleSeg(q, vec2(0.0), m, 1.2 * w, 0.85 * w), scribbleSeg(q, m, b, 0.85 * w, 0.35 * w)));
    }
    return d;
  }
  float s = (kind - scribbleLoops - scribbleFan) / max(1.0 - scribbleLoops - scribbleFan, 1e-3);
  float n = s < 0.35 ? 1.0 : (s < 0.8 ? 2.0 : 3.0);
  for (int i = 0; i < 3; i++) {
    if (float(i) >= n) break;
    float fi = float(i) - 0.5 * (n - 1.0);
    vec3 ki = k + float(i) * 7.1;
    float hi = h * (0.7 + 0.4 * hash3(ki + 5.3));
    vec2 a = vec2(fi * 0.3 * h, 0.0);
    vec2 b = a + vec2(fi * 0.2 * h + (hash3(ki + 6.1) - 0.5) * 0.25 * h, hi);
    d = min(d, scribbleSeg(q, a, b, 1.3 * w, 0.5 * w));
  }
  return d;
}
// A big tuft in its upright frame (origin at its foot): 5 to 10 blades of 2 segments each.
float scribbleTuft(vec2 q, vec3 k) {
  float h = scribbleTuftHeight * (0.6 + 0.6 * hash3(k + 1.7));
  float w = 1.2 * scribbleInkWidth;
  q.x += scribbleWobble * h * 0.5 * (noise3(vec3(q.y * 25.0, k.x * 3.1, k.y * 1.7)) - 0.5);
  float kind = hash3(k + 2.3);
  float spread = kind < 0.4 ? 1.5 : (kind < 0.75 ? 0.6 : 1.1);
  float droop = kind < 0.75 ? 1.4 : 2.8;
  float foot = kind < 0.4 ? 0.3 : 0.12;
  float n = 5.0 + floor(6.0 * hash3(k + 3.1));
  float d = 1e5;
  for (int i = 0; i < 10; i++) {
    if (float(i) >= n) break;
    vec3 ki = k + float(i) * 3.7;
    float f = float(i) / (n - 1.0) - 0.5;
    float ang = f * spread + (hash3(ki + 4.3) - 0.5) * 0.35;
    float hi = h * (0.45 + 0.55 * hash3(ki + 5.9)) * (1.0 - (kind < 0.75 ? 0.45 : 0.1) * abs(f));
    vec2 a = vec2(f * foot * h, 0.0);
    vec2 m = a + vec2(sin(ang), cos(ang)) * 0.55 * hi;
    float ang2 = ang * droop + (hash3(ki + 6.1) - 0.5) * 0.3;
    vec2 b = m + vec2(sin(ang2), cos(ang2)) * 0.45 * hi;
    d = min(d, min(scribbleSeg(q, a, m, w, 0.7 * w), scribbleSeg(q, m, b, 0.7 * w, 0.15 * w)));
  }
  return d;
}
vec3 scribbleSurface() {
  vec3 p = vScribbleP;
  if (vScribbleN.y < 0.5) {
    float streak = fbm3(vec3((p.x + p.z) * 40.0, p.y * 3.0, scribbleSeed));
    vec3 side = scribbleSide * (1.0 + 0.3 * (streak - 0.5));
    if (scribbleLip <= 0.0) return side;
    float lipEdge = scribbleBlockH - scribbleLip * (0.6 + 0.8 * noise3(vec3((p.x + p.z) * 9.0, scribbleSeed, 3.1)));
    float px = max(fwidth(p.y), 1e-5);
    float lip = smoothstep(lipEdge - 0.5 * px, lipEdge + 0.5 * px, p.y);
    float line = 1.0 - smoothstep(scribbleInkWidth - 0.5 * px, scribbleInkWidth + 0.5 * px, abs(p.y - lipEdge));
    return mix(mix(side, scribbleTop * 0.78, lip), scribbleInk, line);
  }
  vec2 g = vScribbleW.xz;
  vec3 c = scribbleTop * (1.0 + scribbleMottle * (fbm3(vec3(g * 4.0, 0.0)) - 0.5));
  float big = smoothstep(0.3, 0.7, fbm3(vec3(g * scribbleBigScale, 11.0)));
  c *= mix(1.0 - scribbleBig, 1.0 + scribbleBig, big);
  c = mix(c, c * vec3(1.05, 1.03, 0.88), big * scribbleBig * 2.0);
  vec3 toEye = normalize(cameraPosition - vScribbleW);
  float sinElev = clamp(toEye.y, 0.3, 1.0);
  vec2 fwd = -toEye.xz;
  fwd = length(fwd) > 1e-3 ? normalize(fwd) : vec2(0.0, -1.0);
  vec2 right = vec2(-fwd.y, fwd.x);
  float px = max(fwidth(g.x), fwidth(g.y));
  float across = dot(g, right);
  float markPx = scribbleHeight / max(length(vec2(dFdx(across), dFdy(across))), 1e-6);
  float fade = smoothstep(scribbleFade.x, scribbleFade.y, markPx);
  float detail = smoothstep(1.5, 4.0, 0.04 / px);
  if (scribblePebbles > 0.0 && detail > 0.0) {
    float pd = min(scribblePebbleD(g, 0.5, scribblePebbles, 43.0 + scribbleSeed), 0.05);
    float ppx = max(fwidth(pd), 1e-5);
    c = mix(c, scribblePebbleInk, detail * (1.0 - smoothstep(0.7 * scribbleInkWidth - 0.5 * ppx, 0.7 * scribbleInkWidth + 0.5 * ppx, abs(pd))));
  }
#ifdef SCRIBBLE_PATH
  float pe = pathEdge(g);
  float pepx = max(fwidth(pe), 1e-5);
  if (pe > 0.0) c *= 1.0 - pathShade * (1.0 - smoothstep(0.0, pathShadeWidth, pe));
  vec3 dirt = pathDirt * (1.0 + pathMottle * (2.0 * fbm3(vec3(g * 2.5, 3.1)) - 1.0));
  if (pathTracks > 0.0) {
    vec2 span = pathBounds.zw - pathBounds.xy;
    float fd = texture2D(pathField, (g - pathBounds.xy) / span).r;
    float fpx = max(fwidth(fd), 1e-5);
    vec2 grad = (vec2(texture2D(pathField, (g + vec2(0.05, 0.0) - pathBounds.xy) / span).r, texture2D(pathField, (g + vec2(0.0, 0.05) - pathBounds.xy) / span).r) - fd) / 0.05;
    float steep = smoothstep(0.55, 0.85, length(grad));
    float inkW = 0.7 * scribbleInkWidth;
    for (int i = 0; i < 2; i++) {
      float fi = float(i);
      float level = -0.08 - 0.1 * fi + 0.03 * (2.0 * noise3(vec3(g * 0.6, 13.0 + fi)) - 1.0);
      float body = steep * clamp((noise3(vec3(g * 1.1, 21.0 + 7.0 * fi)) - mix(0.85, 0.3, pathTracks)) / 0.12, 0.0, 1.0);
      float sd = abs(fd - level) - pathTrackWidth * body + 2.0 * inkW * (1.0 - body);
      dirt = mix(dirt, pathTrack, 1.0 - smoothstep(-0.5 * fpx, 0.5 * fpx, sd));
      dirt = mix(dirt, pathInk, 1.0 - smoothstep(inkW - 0.5 * fpx, inkW + 0.5 * fpx, abs(sd)));
    }
  }
  if (fade > 0.0 && pathPebbles > 0.0) {
    float pd = min(scribblePebbleD(g, 0.22, pathPebbles, 41.0), 0.05);
    float ppx = max(fwidth(pd), 1e-5);
    dirt = mix(dirt, pathInk, fade * (1.0 - smoothstep(0.7 * scribbleInkWidth - 0.5 * ppx, 0.7 * scribbleInkWidth + 0.5 * ppx, abs(pd))));
  }
  c = mix(c, dirt, 1.0 - smoothstep(-0.5 * pepx, 0.5 * pepx, pe));
#else
  float pe = 1.0;
  float pepx = 1.0;
#endif
  if (scribbleLeaves > 0.0 && detail > 0.0) {
    const float lc = 0.7;
    vec2 l0 = floor(g / lc);
    float ld = 1e5;
    float shade = 0.0;
    for (int i = -1; i <= 1; i++) {
      for (int j = -1; j <= 1; j++) {
        vec2 cl = l0 + vec2(float(i), float(j));
        vec3 k = vec3(cl, 71.0 + scribbleSeed);
        if (hash3(k) > scribbleLeaves) continue;
        vec2 o = g - (cl + 0.15 + 0.7 * vec2(hash3(k + 1.3), hash3(k + 2.1))) * lc;
        float a = hash3(k + 3.9) * 6.283;
        o = vec2(cos(a) * o.x - sin(a) * o.y, sin(a) * o.x + cos(a) * o.y);
        float L = 0.06 + 0.04 * hash3(k + 4.4);
        float W = L * (0.35 + 0.15 * hash3(k + 5.2));
        float sd = max(abs(o.x) - L, abs(o.y) - W * (1.0 - o.x * o.x / (L * L)));
        if (sd < ld) {
          ld = sd;
          shade = floor(3.0 * hash3(k + 6.6)) * 0.5;
        }
      }
    }
    ld = min(ld, 0.05);
    float lpx = max(fwidth(ld), 1e-5);
    c = mix(c, mix(scribbleLeaf1, scribbleLeaf2, shade), detail * (1.0 - smoothstep(-0.5 * lpx, 0.5 * lpx, ld)));
    c = mix(c, scribblePebbleInk, detail * (1.0 - smoothstep(0.6 * scribbleInkWidth - 0.5 * lpx, 0.6 * scribbleInkWidth + 0.5 * lpx, abs(ld))));
  }
  float d = 1e5;
  vec2 c0 = floor(g / scribbleCell);
  for (int i = -1; i <= 1 && fade > 0.0; i++) {
    for (int j = -1; j <= 1; j++) {
      vec2 cell = c0 + vec2(float(i), float(j));
      vec3 k = vec3(cell, scribbleSeed);
      vec2 a = (cell + 0.15 + 0.7 * vec2(hash3(k + 8.3), hash3(k + 9.1))) * scribbleCell;
      float patches = smoothstep(0.45, 0.6, fbm3(vec3(a * scribbleClusterScale, 7.3)));
      if (hash3(k + 0.7) > scribbleDensity * mix(1.0, patches, scribbleCluster)) continue;
#ifdef SCRIBBLE_PATH
      if (pathEdge(a) < pathFoot) continue;
#endif
      vec2 o = g - a;
      d = min(d, scribbleMark(vec2(dot(o, right), dot(o, fwd) * sinElev), k));
    }
  }
  c = mix(c, scribbleInk, scribbleInkAmount * fade * (1.0 - smoothstep(-0.5 * px, 0.5 * px, d)));
  float tuftFade = smoothstep(4.0, 10.0, markPx * scribbleTuftHeight / scribbleHeight);
  if (scribbleTufts > 0.0 && tuftFade > 0.0) {
    const float tc = 2.0;
    vec2 t0 = floor(g / tc);
    float dt = 1e5;
    for (int i = -1; i <= 1; i++) {
      for (int j = -1; j <= 1; j++) {
        vec2 cell = t0 + vec2(float(i), float(j));
        vec3 k = vec3(cell, scribbleSeed + 50.0);
        if (hash3(k + 0.3) > scribbleTufts) continue;
        vec2 a = (cell + 0.15 + 0.7 * vec2(hash3(k + 8.3), hash3(k + 9.1))) * tc;
#ifdef SCRIBBLE_PATH
        if (pathEdge(a) < pathFoot + 0.1) continue;
#endif
        vec2 o = g - a;
        dt = min(dt, scribbleTuft(vec2(dot(o, right), dot(o, fwd) * sinElev), k));
      }
    }
    c = mix(c, scribbleInk, scribbleInkAmount * tuftFade * (1.0 - smoothstep(-0.5 * px, 0.5 * px, dt)));
  }
  return scribblePathLine(c, pe, pepx);
}`;

const vertexBody = /* glsl */ `
#include <begin_vertex>
vScribbleP = position;
vScribbleN = normal;
vScribbleW = (modelMatrix * vec4(position, 1.0)).xyz;`;

globalThis.SCRIBBLE = {
  patch(shader, uniforms) {
    Object.assign(shader.uniforms, uniforms);
    shader.vertexShader = 'varying vec3 vScribbleP;\nvarying vec3 vScribbleN;\nvarying vec3 vScribbleW;\n'
      + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
    shader.fragmentShader = fragmentHead() + '\n' + shader.fragmentShader
      .replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.rgb = scribbleSurface();');
  },
};
})();

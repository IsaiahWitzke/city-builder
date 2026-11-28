(function () {
  const { ROOF_ATTRIBUTES } = globalThis.WOOD;
  // Slate tiles on one flat slab, only in the shader. Tile coordinates: u along the ridge (object z) and v
  // down the slope (object x). Row r has its lower edge at slateTop + (r + slateTopRow) * slateExposure.
  // Each tile is a rounded box, turned a little about the middle of its lower edge.
  // Each tile is a tilted plane: its height above the slab goes from 0 where it comes out from under the row
  // above to slateThick at its lower edge. For each pixel, the shader follows the view ray: it tests each
  // row at the height where the ray meets that row's plane, so the rows move against each other when the
  // camera moves. If the point that the ray hits lies under the outline of a higher tile, the ray went in
  // through the front face of that tile, so the pixel shows that face. The same test along the light
  // direction gives the cast shadow.
  const vertexHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vAxisU;
varying vec3 vAxisV;
varying vec3 vWorld;
varying vec3 vWorldU;
varying vec3 vWorldV;
varying vec3 vWorldN;
#ifdef ROOF_FRAME
${ROOF_ATTRIBUTES}
#endif
`;
  // With ROOF_FRAME, a roof made of many flat pieces in world space (no model transform) carries its tile frame
  // in attributes: roofP is the slab position (x down the slope from the ridge, z along the ridge), roofU, roofV,
  // and roofN are the world axes of its plane, and roofTop is 1 on the top face.
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vObject = position;
vObjectNormal = normal;
vAxisU = normalize(normalMatrix * vec3(0.0, 0.0, 1.0));
vAxisV = normalize(normalMatrix * vec3(1.0, 0.0, 0.0));
vWorld = (modelMatrix * vec4(position, 1.0)).xyz;
vWorldU = normalize(mat3(modelMatrix) * vec3(0.0, 0.0, 1.0));
vWorldV = normalize(mat3(modelMatrix) * vec3(1.0, 0.0, 0.0));
vWorldN = normalize(mat3(modelMatrix) * vec3(0.0, 1.0, 0.0));
#ifdef ROOF_FRAME
vObject = roofP;
vObjectNormal = vec3(0.0, roofTop, 0.0);
vAxisU = normalize(normalMatrix * roofU);
vAxisV = normalize(normalMatrix * roofV);
vWorldU = roofU;
vWorldV = roofV;
vWorldN = roofN;
#endif`;

  const fragmentHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vAxisU;
varying vec3 vAxisV;
varying vec3 vWorld;
varying vec3 vWorldU;
varying vec3 vWorldV;
varying vec3 vWorldN;
uniform float slateHalf;
uniform float slateTop;
uniform float slateExposure;
uniform float slateWidth;
uniform float slateHeight;
uniform float slateThick;
uniform float slateGap;
uniform float slateWidthVar;
uniform float slateTurn;
uniform float slateWave;
uniform float slateRadius;
uniform float slateRough;
uniform float slateSeed;
uniform vec3 slateColor;
uniform vec3 slateGapColor;
uniform float slateColorVar;
uniform float slateGradient;
uniform float slateNoise;
uniform float slateNoiseScale;
uniform float slateBevel;
uniform float slateBevelStrength;
uniform float slateTiltVar;
uniform float slateFace;
uniform float slateParallax;
uniform float slateShadowStrength;
uniform float slateShadowSoftness;
uniform float slateShadowLength;
uniform float slateShadowBias;
uniform vec3 slateLight;
uniform float slateLines;
uniform vec3 slateLineColor;
uniform float slateLineWidth;
uniform float slateLineWobble;
uniform float slateLineScale;
uniform float slateLineStrength;
uniform float slateSideLine;
uniform float slateStrokes;
uniform float slateStrokeStrength;
uniform float slateStrokeLength;
uniform float slateStrokeWidth;
uniform float slateTopRow;
uniform float slateLastRow;
uniform float slateBlotch;
uniform float slateBlotchScale;
uniform float slateEdgeLight;
uniform float slateEdgeWidth;
uniform float slateCracks;
uniform float slateCrackStrength;
uniform float slateWood;
uniform float slateWoodGrain;
uniform float slateParallaxFade;
${globalThis.GLSL_NOISE}
struct Slate { vec2 pivot; float a; float width; vec3 k; vec2 rLow; };
struct SlateHit { float h; float row; Slate t; vec2 p; };
SlateHit gHit;
float gFace = 0.0;
vec2 sView;
vec2 sLight;

float slatePitch() {
  float pitch = slateWidth + slateGap;
  return 2.0 * slateHalf / max(1.0, floor(2.0 * slateHalf / pitch + 0.5));
}
// Edge i of a row. Tile (row, col) lies between edges col and col + 1. The pitch fits a whole number of
// tiles in the slab length, and edges closer than 0.6 tile to a gable move onto it, so no small pieces stay.
float slateEdgeX(float row, float i) {
  float pitch = slatePitch();
  float j = hash3(vec3(row * 1.17 + 0.31, i * 0.73 + 0.57, slateSeed * 0.37 + 5.1)) - 0.5;
  float e = -slateHalf + (i + 0.5 * mod(row, 2.0)) * pitch + j * slateWidthVar * pitch;
  if (e + slateHalf < 0.6 * pitch) e = -slateHalf;
  if (slateHalf - e < 0.6 * pitch) e = slateHalf;
  return clamp(e, -slateHalf, slateHalf);
}
float slateLower(float row) {
  return slateTop + (row + slateTopRow) * slateExposure;
}
Slate slateAt(float row, float col) {
  Slate t;
  t.k = vec3(row * 1.17 + 0.31, col * 0.73 + 0.57, slateSeed * 0.37 + 0.11);
  float left = slateEdgeX(row, col) + 0.5 * slateGap;
  float right = slateEdgeX(row, col + 1.0) - 0.5 * slateGap;
  t.width = right - left > 0.03 ? right - left : -1.0;
  t.pivot = vec2(0.5 * (left + right), slateLower(row) + (hash3(t.k + 8.1) - 0.5) * slateWave);
  t.a = (hash3(t.k + 4.4) - 0.5) * 2.0 * slateTurn;
  t.rLow = slateRadius * (0.3 + 1.4 * vec2(hash3(t.k + 1.1), hash3(t.k + 2.2)));
  return t;
}
// Tile coordinates with the origin at the tile center; +y is down the slope, the lower edge is at +height/2.
vec2 slateLocal(vec2 p, Slate t) {
  vec2 d = p - t.pivot;
  float c = cos(t.a);
  float s = sin(t.a);
  return vec2(c * d.x + s * d.y, -s * d.x + c * d.y) + vec2(0.0, 0.5 * slateHeight);
}
float slateBox(vec2 q, float width, vec2 rLow) {
  vec2 b = vec2(0.5 * width, 0.5 * slateHeight);
  float r = q.y > 0.0 ? (q.x > 0.0 ? rLow.x : rLow.y) : slateRadius;
  r = min(r, 0.45 * min(b.x, b.y));
  vec2 w = abs(q) - b + r;
  return min(max(w.x, w.y), 0.0) + length(max(w, 0.0)) - r;
}
float slateDist(vec2 p, Slate t) {
  if (t.width < 0.0) return 1e5;
  vec2 q = slateLocal(p, t);
  float d = slateBox(q, t.width, t.rLow);
  if (abs(d) < 0.02) d += slateRough * (2.0 * noise3(vec3(q * 60.0, t.k.x * 7.0 + t.k.y * 3.0)) - 1.0);
  return d;
}
// The rows that can touch y: only rows 0 (at the ridge) to slateLastRow (at the eave), so no thin piece of
// a row past the slab edge shows. Row 0 is taller than its distance to the ridge, so it covers up to it.
vec2 slateRows(float y, float margin) {
  return vec2(max(ceil((y - margin - slateTop) / slateExposure - slateTopRow), 0.0),
              min(floor((y + slateHeight + margin - slateTop) / slateExposure - slateTopRow), slateLastRow));
}
float slateColumn(float x, float row) {
  return floor((x + slateHalf) / slatePitch() - 0.5 * mod(row, 2.0));
}
void slateRays() {
  vec3 v = normalize(cameraPosition - vWorld);
  vec3 vt = vec3(dot(v, vWorldU), dot(v, vWorldV), dot(v, vWorldN));
  sView = slateParallax * vt.xy / max(vt.z, 0.3);
  vec3 l = normalize(slateLight);
  vec3 lt = vec3(dot(l, vWorldU), dot(l, vWorldV), dot(l, vWorldN));
  sLight = lt.xy / max(lt.z, 0.3);
}
// The visible tile: rows from the ridge down. Each row is tested where the view ray meets its plane, so the
// first row that contains that point is the highest surface on the ray.
SlateHit slateFind(vec2 p) {
  SlateHit hit;
  hit.h = 0.0;
  hit.row = 1e5;
  hit.p = p;
  float g = slateThick / slateExposure;
  vec2 rows = slateRows(p.y, slateWave + 0.02 + length(sView) * slateThick);
  for (float r = rows.x; r <= rows.y; r += 1.0) {
    float h = (slateThick - g * (slateLower(r) - p.y)) / max(1.0 - g * sView.y, 0.3);
    vec2 q = p + sView * h;
    float c0 = slateColumn(q.x, r);
    for (float c = c0 - 1.0; c <= c0 + 1.0; c += 1.0) {
      Slate t = slateAt(r, c);
      if (slateDist(q, t) < 0.0) {
        hit.h = h;
        hit.row = r;
        hit.t = t;
        hit.p = q;
        return hit;
      }
    }
  }
  return hit;
}
// 1 where x lies inside a tile of a row above 'below' (smoothed over 'soft').
float slateCover(vec2 x, float below, float soft) {
  float cover = 0.0;
  vec2 rows = slateRows(x.y, slateWave + 0.02);
  for (float r = rows.x; r <= min(rows.y, below - 1.0); r += 1.0) {
    float c0 = slateColumn(x.x, r);
    for (float c = c0 - 1.0; c <= c0 + 1.0; c += 1.0) {
      cover = max(cover, 1.0 - smoothstep(-0.5 * soft, soft, slateDist(x, slateAt(r, c))));
    }
  }
  return cover;
}
float slateLineProfile(float d, vec2 q, float w, float px) {
  float bottom = smoothstep(0.5 * slateHeight - 0.04, 0.5 * slateHeight - 0.01, q.y);
  float width = w * mix(slateSideLine, 1.0, bottom);
  return 1.0 - smoothstep(0.5 * width - 0.75, 0.5 * width + 0.75, abs(d) / px);
}
// Lines on the visible edges: the outline of the visible tile, and the top edge of the front face of each
// higher tile, where the view ray passes at the height of its lower edge. Lower edges get thicker lines.
float slateLine(vec2 p, SlateHit hit, float w, float px) {
  float line = 0.0;
  if (hit.row < 1e4) {
    vec2 q = slateLocal(hit.p, hit.t);
    line = slateLineProfile(slateDist(hit.p, hit.t), q, w, px);
  }
  vec2 x = p + sView * slateThick;
  vec2 rows = slateRows(x.y, slateWave + 0.02);
  for (float r = rows.x; r <= min(rows.y, hit.row - 1.0); r += 1.0) {
    float c0 = slateColumn(x.x, r);
    for (float c = c0 - 1.0; c <= c0 + 1.0; c += 1.0) {
      Slate t = slateAt(r, c);
      line = max(line, slateLineProfile(slateDist(x, t), slateLocal(x, t), w, px));
    }
  }
  return line;
}
// Thin dark strokes up from the lower edge, in 0 to 2 groups of 3 for each tile.
float slateStrokeMarks(vec2 q, float width, vec3 k, float px) {
  float s = 0.0;
  float hh = 0.5 * slateHeight;
  for (int j = 0; j < 2; j++) {
    vec3 kj = k + float(j) * 17.3;
    if (hash3(kj + 21.1) > slateStrokes) continue;
    float cx = (hash3(kj + 22.7) - 0.5) * 0.7 * width;
    float groupAng = (hash3(kj + 25.7) - 0.5) * 0.5;
    for (int i = 0; i < 3; i++) {
      vec3 ki = kj + float(i) * 5.1;
      float len = slateStrokeLength * slateExposure * (0.4 + 0.6 * hash3(ki + 24.3));
      float ang = groupAng + (hash3(ki + 27.3) - 0.5) * 0.08;
      vec2 o = q - vec2(cx + (float(i) - 1.0) * 0.012 + (hash3(ki + 23.9) - 0.5) * 0.008, hh - 0.004);
      float t = dot(o, vec2(sin(ang), -cos(ang))) / len;
      float across = abs(dot(o, vec2(cos(ang), sin(ang))));
      float half_ = slateStrokeWidth * (0.5 + hash3(ki + 26.1)) * pow(max(1.0 - t, 0.0), 1.5);
      float on = step(0.0, t) * step(t, 1.0);
      s = max(s, on * (1.0 - smoothstep(half_ - 0.5 * px, half_ + 0.5 * px, across)));
    }
  }
  return s;
}
// A thin, jagged crack from c0 in direction ang: x is dark, y is a light line on one side of it.
vec2 slateCrackLine(vec2 q, vec2 c0, float ang, float len, vec3 k, float px) {
  vec2 dir = vec2(cos(ang), sin(ang));
  vec2 o = q - c0;
  float along = dot(o, dir);
  float t = along / len;
  if (t < 0.0 || t > 1.0) return vec2(0.0);
  float wiggle = 0.004 * (2.0 * noise3(vec3(along * 45.0, k.x * 5.0, k.y * 5.0)) - 1.0)
               + 0.0015 * (2.0 * noise3(vec3(along * 160.0, k.y * 3.0, 1.7)) - 1.0);
  float across = dot(o, vec2(-dir.y, dir.x)) - wiggle;
  float w = 0.0011 * sqrt(sin(3.14159 * t));
  float dark = 1.0 - smoothstep(w - 0.5 * px, w + 0.5 * px, abs(across));
  float light = 1.0 - smoothstep(0.6 * w - 0.5 * px, 0.6 * w + 0.5 * px, abs(across - 0.0028));
  return vec2(dark, light * (1.0 - dark));
}
// Painted wear on the visible tile: soft light and dark blotches, a broken light edge just inside the
// outline, and on some tiles a crack with one branch.
vec3 slateWear(vec2 q, float d, Slate t, float lineM, float px) {
  vec3 k = t.k;
  float n = fbm3(vec3(q * slateBlotchScale, 0.0) + k * 7.0);
  float blotch = slateBlotch * (smoothstep(0.55, 0.62, n) - 0.8 * (1.0 - smoothstep(0.38, 0.45, n)));
  float inner = -d - lineM;
  float edge = smoothstep(0.0, 0.3 * slateEdgeWidth, inner) * (1.0 - smoothstep(0.6 * slateEdgeWidth, slateEdgeWidth, inner));
  edge *= smoothstep(0.42, 0.55, noise3(vec3(q * 30.0, k.x * 3.0 + k.y)));
  vec2 crack = vec2(0.0);
  if (hash3(k + 31.7) < slateCracks) {
    float hh = 0.5 * slateHeight;
    vec2 c0 = vec2((hash3(k + 32.3) - 0.5) * 0.8 * t.width, hh - slateExposure * (0.25 + 0.6 * hash3(k + 33.1)));
    float ang = (hash3(k + 34.9) - 0.5) * 1.6 + (hash3(k + 35.3) > 0.5 ? 0.0 : 3.14159);
    float len = t.width * (0.35 + 0.4 * hash3(k + 36.7));
    crack = slateCrackLine(q, c0, ang, len, k, px);
    vec2 mid = c0 + vec2(cos(ang), sin(ang)) * len * (0.3 + 0.4 * hash3(k + 37.1));
    crack = max(crack, slateCrackLine(q, mid, ang + (hash3(k + 38.3) > 0.5 ? 0.7 : -0.7), len * 0.4, k + 9.1, px));
  }
  return vec3(blotch, edge * slateEdgeLight, 0.0) + vec3(0.0, crack.y * 0.5 * slateCrackStrength, crack.x * slateCrackStrength);
}
// The parallax goes to 0 within slateParallaxFade of the gables, the ridge, and the eave, so the tiles there
// line up with the real slab edges (the edges do not move with the view; only the painted tiles do).
float slateEdgeFade(vec2 p) {
  float eave = slateLower(slateLastRow);
  float d = min(slateHalf - abs(p.x), min(p.y - slateTop, eave - p.y));
  return smoothstep(0.0, max(slateParallaxFade, 1e-4), d);
}
vec3 slateSurface(vec3 obj) {
  if (vObjectNormal.y < 0.5) return slateColor * 0.5;
  slateRays();
  vec2 p = vec2(obj.z, obj.x);
  sView *= slateEdgeFade(p);
  float px = max(fwidth(p.x), fwidth(p.y));
  SlateHit hit = slateFind(p);
  gHit = hit;
  float face = slateCover(hit.p, hit.row, px);
  gFace = face;
  vec2 lightAt = hit.p + sLight * max(slateThick - hit.h, 0.0) * slateShadowLength - vec2(0.0, slateShadowBias);
  float shadow = slateCover(lightAt, hit.row, slateShadowSoftness) * slateShadowStrength;
  vec3 c = slateGapColor;
  float w = slateLineWidth * max(0.2, 1.0 + slateLineWobble * (2.0 * noise3(vec3(p * slateLineScale, 0.0)) - 1.0));
  w = min(w, 0.15 * slateExposure / px);
  if (hit.row < 1e4) {
    vec2 q = slateLocal(hit.p, hit.t);
    vec3 k = hit.t.k;
    float turn = (hash3(k + 3.3) - 0.5) * 1.2;
    float ramp = clamp(dot(vec2(q.x / max(hit.t.width, 0.01), (q.y - 0.5 * slateHeight) / slateExposure + 0.5), vec2(sin(turn), cos(turn))) + 0.5, 0.0, 1.0);
    float gradient = 1.0 + slateGradient * (2.0 * ramp - 1.0);
    float light = 1.0 + slateColorVar * (2.0 * hash3(k + 5.7) - 1.0);
    float grain = fbm3(vec3(q * slateNoiseScale, 0.0) + k * 13.0) - 0.5;
    float marks = slateStrokeMarks(q, hit.t.width, k, px);
    vec3 wear = slateWear(q, slateDist(hit.p, hit.t), hit.t, slateLines > 0.5 ? 0.5 * w * px : 0.0, px);
    c = slateColor * light * gradient * (1.0 + grain * slateNoise + wear.x + wear.y) * (1.0 - marks * slateStrokeStrength) * (1.0 - wear.z);
    if (slateWood > 0.5) {
      // Wood shingles: dark grain lines along the slope, from noise stretched down the tile.
      float g1 = noise3(vec3(q.x * 90.0, q.y * 2.5, k.x * 5.0 + k.y * 3.0));
      float g2 = noise3(vec3(q.x * 230.0, q.y * 5.0, k.y * 7.0 + 1.3));
      c *= 1.0 - slateWoodGrain * (0.65 * smoothstep(0.58, 0.78, g1) + 0.35 * smoothstep(0.62, 0.82, g2));
    }
  }
  c = mix(c, slateColor * (1.0 - slateFace), face);
  c *= 1.0 - shadow * (1.0 - face);
  if (slateLines > 0.5) {
    c = mix(c, slateLineColor, slateLine(p, hit, w, px) * slateLineStrength);
  }
  return c;
}
vec3 slateNormal(vec3 normal) {
  if (vObjectNormal.y < 0.5) return normal;
  if (gFace > 0.5) return normalize(0.4 * normal + vAxisV);
  if (gHit.row > 1e4) return normal;
  Slate t = gHit.t;
  vec2 q = slateLocal(gHit.p, t);
  vec2 e = vec2(0.001, 0.0);
  vec2 gq = vec2(slateBox(q + e.xy, t.width, t.rLow) - slateBox(q - e.xy, t.width, t.rLow),
                 slateBox(q + e.yx, t.width, t.rLow) - slateBox(q - e.yx, t.width, t.rLow)) / (2.0 * e.x);
  float c = cos(t.a);
  float s = sin(t.a);
  vec2 g = vec2(c * gq.x - s * gq.y, s * gq.x + c * gq.y);
  float rim = 1.0 - smoothstep(0.0, slateBevel, -slateBox(q, t.width, t.rLow));
  float tilt = slateThick / slateExposure + slateTiltVar * (2.0 * hash3(t.k + 11.3) - 1.0);
  float lean = slateTiltVar * (2.0 * hash3(t.k + 13.9) - 1.0);
  return normalize(normal + (g.x * vAxisU + g.y * vAxisV) * rim * slateBevelStrength - vAxisV * tilt + vAxisU * lean);
}
`;
  const colorBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = slateSurface(vObject);`;
  const normalBody = /* glsl */ `
#include <normal_fragment_maps>
normal = slateNormal(normal);`;

  globalThis.SLATE = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader
        .replace('#include <color_fragment>', colorBody)
        .replace('#include <normal_fragment_maps>', normalBody);
    },
  };
})();

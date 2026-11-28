(function () {
  // One roof tile, only in the shader, on the top face of a flat slab. Tile coordinates: u along the ridge
  // (object z) and v down the slope (object x), the same as the plank roof. The tile is a quad with rounded
  // corners, wider at the top than at the bottom, with random side slopes, from its signed distance d
  // (negative inside). Near its edge the normal tilts outward, so the light shows a rounded bevel; the whole
  // tile leans with its lower edge up; the tile shape, moved down the slope and blurred, darkens the surface
  // under its lower edge; and soft fbm noise gives the tile a little texture.
  // With tileGrid on, tiles lie in staggered rows down the slope. Rows are closer together than the tile
  // height, so each row lies on the upper part of the row below it: the visible tile is the one from the
  // highest row that contains the pixel, and only tiles from higher rows cast a shadow on it. Each tile
  // gets its own random key from its row and column.
  // With tileRowMode on, the mesh is one row strip (row tileRowIndex, centered on the object origin), and
  // the rows above and below are their own meshes. Pixels outside the tiles of the strip are cut away, so the
  // row below shows through. The tiles of a strip fit its length (tileRowHalf on each side of the origin):
  // whole tiles at both ends, a 1.5-wide tile at the ends of shifted rows, and no narrowing or gap on the
  // outer side of an end tile.
  const vertexHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vAxisU;
varying vec3 vAxisV;`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vObject = position;
vObjectNormal = normal;
vAxisU = normalize(normalMatrix * vec3(0.0, 0.0, 1.0));
vAxisV = normalize(normalMatrix * vec3(1.0, 0.0, 0.0));`;

  const fragmentHead = /* glsl */ `
varying vec3 vObject;
varying vec3 vObjectNormal;
varying vec3 vAxisU;
varying vec3 vAxisV;
uniform vec2 tileSize;
uniform float tileRadius;
uniform vec3 tileColor;
uniform vec3 tileGapColor;
uniform float tileEdgeDark;
uniform float tileBevel;
uniform float tileBevelStrength;
uniform float tileTilt;
uniform float tileShadowOffset;
uniform float tileShadowSoftness;
uniform float tileShadowStrength;
uniform float tileTaper;
uniform float tileSideJitter;
uniform float tileSeed;
uniform float tileNoise;
uniform float tileNoiseScale;
uniform float tileGrid;
uniform float tileExposure;
uniform float tileGap;
uniform float tileColorVar;
uniform float tileTiltVar;
uniform float tileRowWave;
uniform float tileCurve;
uniform float tileHueVar;
uniform float tileLines;
uniform vec3 tileLineColor;
uniform float tileLineWidth;
uniform float tileLineWobble;
uniform float tileLineScale;
uniform float tileWidthVar;
uniform float tileRowMode;
uniform float tileRowIndex;
uniform float tileLineStrength;
uniform float tileRowHalf;
uniform float tileGradient;
uniform float tileRowHeight;
bool tileCut = false;
${globalThis.GLSL_NOISE}
// The tile height: in row mode the strip can be shorter than a tile (the short top row at the ridge).
float tileHeight() {
  return tileRowMode > 0.5 && tileRowHeight > 0.0 ? tileRowHeight : tileSize.y;
}
// Signed distance to a convex hexagon with its corners in order.
float hexDistance(vec2 p, vec2 v[6]) {
  float dist = dot(p - v[0], p - v[0]);
  float s = 1.0;
  for (int i = 0, j = 5; i < 6; j = i, i++) {
    vec2 e = v[j] - v[i];
    vec2 w = p - v[i];
    vec2 m = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    dist = min(dist, dot(m, m));
    bvec3 cond = bvec3(p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x);
    if (all(cond) || all(not(cond))) s *= -1.0;
  }
  return s * sqrt(dist);
}
// The tile: full width with straight sides for most of its height, so neighbors almost touch. Only over
// the lowest part (tileCurve times the height) do the sides go inward, by tileTaper plus a random amount
// for each side. The corners are rounded by shrinking the shape and growing the distance by the radius.
float tileShape(vec2 q, vec3 k, float width, vec2 ends) {
  if (width <= 0.0) return 1e5;
  float r = min(tileRadius, 0.25 * min(width, tileHeight()));
  float hw = 0.5 * width - r;
  float hh = 0.5 * tileHeight() - r;
  float start = hh - tileCurve * tileHeight();
  float inL = (1.0 - ends.x) * (tileTaper + hash3(k) * tileSideJitter) * 0.5 * width;
  float inR = (1.0 - ends.y) * (tileTaper + hash3(k + 2.9) * tileSideJitter) * 0.5 * width;
  vec2 v[6] = vec2[6](vec2(-hw, -hh), vec2(hw, -hh), vec2(hw, start), vec2(hw - inR, hh), vec2(-hw + inL, hh), vec2(-hw, start));
  return hexDistance(q, v) - r;
}
// The x position of edge i in a row. Tile (row, col) lies between edges col and col + 1, so a random edge
// position makes one tile wider and its neighbor narrower, and the row stays closed. Every second row is
// shifted by half a tile.
// In row mode the tile pitch is stretched a little, so a whole number of tiles fits the strip, and edges
// closer than 0.6 tile to a strip end move onto the end, so no small pieces are left.
float rowPitch() {
  float pitch = tileSize.x + tileGap;
  if (tileRowMode < 0.5) return pitch;
  return 2.0 * tileRowHalf / max(1.0, floor(2.0 * tileRowHalf / pitch + 0.5));
}
float rowEdge(float row, float i) {
  float pitch = rowPitch();
  float j = hash3(vec3(row * 1.17 + 0.31, i * 0.73 + 0.57, tileSeed * 0.37 + 5.1)) - 0.5;
  if (tileRowMode < 0.5) return (i - 0.5) * pitch + mod(row, 2.0) * 0.5 * pitch + j * tileWidthVar * pitch;
  float e = -tileRowHalf + (i + 0.5 * mod(row, 2.0)) * pitch + j * tileWidthVar * pitch;
  if (e + tileRowHalf < 0.6 * pitch) e = -tileRowHalf;
  if (tileRowHalf - e < 0.6 * pitch) e = tileRowHalf;
  return clamp(e, -tileRowHalf, tileRowHalf);
}
struct Tile { vec2 center; float width; vec2 ends; vec3 k; };
Tile tileAt(float row, float col) {
  Tile t;
  t.k = vec3(row * 1.17 + 0.31, col * 0.73 + 0.57, tileSeed * 0.37 + 0.11);
  t.ends = vec2(0.0);
  if (tileGrid < 0.5) {
    t.center = vec2(0.0);
    t.width = tileSize.x;
    return t;
  }
  float a = rowEdge(row, col);
  float b = rowEdge(row, col + 1.0);
  if (tileRowMode > 0.5) {
    t.ends = vec2(a <= -tileRowHalf + 1e-4 ? 1.0 : 0.0, b >= tileRowHalf - 1e-4 ? 1.0 : 0.0);
  }
  float left = a + (1.0 - t.ends.x) * 0.5 * tileGap;
  float right = b - (1.0 - t.ends.y) * 0.5 * tileGap;
  t.width = right - left > 0.02 ? right - left : -1.0;
  float y = tileRowMode > 0.5 ? (row - tileRowIndex) * tileExposure : row * tileExposure + 0.5 * tileSize.y;
  t.center = vec2(0.5 * (left + right), y + (hash3(t.k + 8.1) - 0.5) * tileRowWave);
  return t;
}
float tileDistanceAt(vec2 p, Tile t) {
  return tileShape(p - t.center, t.k, t.width, t.ends);
}
// The rows and columns that can touch p. The single tile is row 0, column 0.
vec4 tileRange(vec2 p, float extraUp) {
  if (tileGrid < 0.5) return vec4(0.0);
  if (tileRowMode > 0.5) return vec4(tileRowIndex - 1.0, tileRowIndex, 0.0, 0.0);
  float r0 = floor((p.y - tileSize.y - tileRowWave - extraUp) / tileExposure);
  float r1 = floor((p.y + tileRowWave) / tileExposure);
  return vec4(r0, r1, 0.0, 0.0);
}
float tileColumn(vec2 p, float row) {
  if (tileGrid < 0.5) return 0.0;
  float pitch = rowPitch();
  if (tileRowMode > 0.5) return floor((p.x + tileRowHalf) / pitch - 0.5 * mod(row, 2.0));
  return floor((p.x - mod(row, 2.0) * 0.5 * pitch) / pitch + 0.5);
}
// The visible tile at p: the one from the highest row (smallest row number) that contains p. If no tile
// contains p, the nearest tile, so its edge can be antialiased. row is 1e5 when p is on the underlay.
struct Hit { float d; vec2 q; vec3 k; float width; vec2 ends; float row; };
Hit findTile(vec2 p) {
  Hit hit;
  hit.d = 1e5;
  hit.row = 1e5;
  vec4 range = tileRange(p, 0.0);
  float spread = tileGrid < 0.5 ? 0.0 : tileRowMode > 0.5 ? 2.0 : 1.0;
  float first = tileRowMode > 0.5 ? range.y : range.x;
  for (float r = first; r <= range.y; r += 1.0) {
    float c0 = tileColumn(p, r);
    for (float c = c0 - spread; c <= c0 + spread; c += 1.0) {
      Tile t = tileAt(r, c);
      float d = tileDistanceAt(p, t);
      bool better = d < 0.0 ? (hit.row > 1e4 || r < hit.row) : (hit.row > 1e4 && d < hit.d);
      if (better) {
        hit.d = d;
        hit.q = p - t.center;
        hit.k = t.k;
        hit.width = t.width;
        hit.ends = t.ends;
        hit.row = d < 0.0 ? r : 1e5;
      }
    }
  }
  return hit;
}
// The shadow on p from the tiles of rows above the visible row: each tile shape, moved down the slope by
// the shadow offset and blurred.
float tileShadow(vec2 p, float visibleRow) {
  if (tileRowMode > 0.5) return 0.0;
  float s = 0.0;
  vec4 range = tileRange(p, tileShadowOffset);
  float last = tileGrid < 0.5 ? (visibleRow > 1e4 ? 0.0 : -1.0) : tileRowMode > 0.5 ? tileRowIndex - 1.0 : min(visibleRow - 1.0, range.y);
  float spread = tileGrid < 0.5 ? 0.0 : tileRowMode > 0.5 ? 2.0 : 1.0;
  for (float r = range.x; r <= last; r += 1.0) {
    float c0 = tileColumn(p, r);
    for (float c = c0 - spread; c <= c0 + spread; c += 1.0) {
      float d = tileDistanceAt(p - vec2(0.0, tileShadowOffset), tileAt(r, c));
      s = max(s, 1.0 - smoothstep(0.0, tileShadowSoftness, d));
    }
  }
  return s;
}
// The distance from p to the nearest tile edge that can be seen: the edge of the visible tile, and the edges
// of tiles in the same or higher rows (they lie on top). Edges of lower rows are hidden.
float tileEdge(vec2 p, Hit hit) {
  float e = abs(hit.d);
  if (tileGrid < 0.5) return e;
  vec4 range = tileRange(p, 0.0);
  float first = tileRowMode > 0.5 ? range.y : range.x;
  float spread = tileRowMode > 0.5 ? 2.0 : 1.0;
  for (float r = first; r <= min(hit.row, range.y); r += 1.0) {
    float c0 = tileColumn(p, r);
    for (float c = c0 - spread; c <= c0 + spread; c += 1.0) {
      e = min(e, abs(tileDistanceAt(p, tileAt(r, c))));
    }
  }
  return e;
}
bool onTop() {
  return abs(normalize(vObjectNormal).y) > 0.5;
}
vec3 tileSurface(vec3 p) {
  if (!onTop()) return tileColor * 0.7;
  vec2 uv = vec2(p.z, p.x);
  Hit hit = findTile(uv);
  float aa = fwidth(hit.d);
  float inside = 1.0 - smoothstep(-aa, aa, hit.d);
  float shadow = tileShadow(uv, hit.row) * tileShadowStrength;
  vec3 under = tileGapColor * (1.0 - shadow);
  float rim = 1.0 - smoothstep(0.0, tileBevel, -hit.d);
  float grain = fbm3(vec3(hit.q * tileNoiseScale, 0.0) + hit.k * 13.0) - 0.5;
  float turn = (hash3(hit.k + 3.3) - 0.5) * 1.2;
  float ramp = clamp(dot(hit.q / vec2(max(hit.width, 0.01), tileHeight()), vec2(sin(turn), cos(turn))) + 0.5, 0.0, 1.0);
  float gradient = 1.0 + tileGradient * (2.0 * ramp - 1.0);
  float light = 1.0 + tileColorVar * (2.0 * hash3(hit.k + 5.7) - 1.0);
  vec3 hue = 1.0 + tileHueVar * (2.0 * vec3(hash3(hit.k + 6.3), hash3(hit.k + 7.1), hash3(hit.k + 8.9)) - 1.0);
  vec3 body = tileColor * light * hue * gradient * (1.0 - rim * tileEdgeDark) * (1.0 + grain * tileNoise) * (1.0 - shadow);
  vec3 c = mix(under, body, inside);
  float px = max(fwidth(uv.x), fwidth(uv.y));
  float w = tileLines > 0.5 ? tileLineWidth * max(0.2, 1.0 + tileLineWobble * (2.0 * noise3(vec3(uv * tileLineScale, 0.0)) - 1.0)) : 0.0;
  w = min(w, 0.12 * tileExposure / px);
  if (tileLines > 0.5) {
    float line = 1.0 - smoothstep(0.5 * w - 0.75, 0.5 * w + 0.75, tileEdge(uv, hit) / px);
    c = mix(c, tileLineColor, line * tileLineStrength);
  }
  tileCut = tileRowMode > 0.5 && hit.d / px > 0.5 * w + 1.0;
  return c;
}
vec3 tileNormal(vec3 normal) {
  if (!onTop()) return normal;
  Hit hit = findTile(vec2(vObject.z, vObject.x));
  if (hit.d > 0.0) return normal;
  vec2 e = vec2(0.001, 0.0);
  vec2 g = vec2(tileShape(hit.q + e.xy, hit.k, hit.width, hit.ends) - tileShape(hit.q - e.xy, hit.k, hit.width, hit.ends),
                tileShape(hit.q + e.yx, hit.k, hit.width, hit.ends) - tileShape(hit.q - e.yx, hit.k, hit.width, hit.ends)) / (2.0 * e.x);
  float rim = 1.0 - smoothstep(0.0, tileBevel, -hit.d);
  float tilt = tileTilt + tileTiltVar * (2.0 * hash3(hit.k + 11.3) - 1.0);
  float lean = tileTiltVar * (2.0 * hash3(hit.k + 13.9) - 1.0);
  return normalize(normal + (g.x * vAxisU + g.y * vAxisV) * rim * tileBevelStrength - vAxisV * tilt + vAxisU * lean);
}`;
  const colorBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = tileSurface(vObject);
if (tileCut) discard;`;
  const normalBody = /* glsl */ `
#include <normal_fragment_maps>
normal = tileNormal(normal);`;

  globalThis.TILE = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader
        .replace('#include <color_fragment>', colorBody)
        .replace('#include <normal_fragment_maps>', normalBody);
    },
  };
})();

(function () {
  // Stone blocks on one beveled slab (object z along the slab, y up, x through it), only in the shader.
  // The slab has blockCourses rows of blocks; the block edges in each row are fitted to the slab length,
  // moved by a random amount, and offset by half a block in every second row. Each block is a rounded box:
  // where 2 blocks meet, the shader draws a dark joint and a line; at the real slab edges, the rounded corners
  // make small notches. blockEnds: 1 where a slab end meets the next slab (a joint), 0 at a real corner.
  const vertexHead = /* glsl */ `
varying vec3 vBlock;
varying vec3 vBlockN;
varying vec3 vBlockAX;
varying vec3 vBlockAY;
varying vec3 vBlockAZ;
`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vBlock = position;
vBlockN = normal;
vBlockAX = normalize(normalMatrix * vec3(1.0, 0.0, 0.0));
vBlockAY = normalize(normalMatrix * vec3(0.0, 1.0, 0.0));
vBlockAZ = normalize(normalMatrix * vec3(0.0, 0.0, 1.0));`;
  const fragmentHead = /* glsl */ `
varying vec3 vBlock;
varying vec3 vBlockN;
varying vec3 vBlockAX;
varying vec3 vBlockAY;
varying vec3 vBlockAZ;
uniform vec3 blockHalf;
uniform vec2 blockEnds;
uniform float blockSeed;
uniform vec3 blockColor;
uniform vec3 blockJointColor;
uniform float blockLength;
uniform float blockLengthVar;
uniform float blockCourses;
uniform float blockGap;
uniform float blockRadius;
uniform float blockColorVar;
uniform float blockMottle;
uniform float blockScale;
uniform float blockEdgeLight;
uniform float blockEdgeWidth;
uniform float blockBottomDark;
uniform float blockBevel;
uniform float blockBevelStrength;
uniform float blockLines;
uniform vec3 blockLineColor;
uniform float blockLineWidth;
uniform float blockLineWobble;
uniform float blockLineScale;
uniform float blockLineStrength;
${globalThis.GLSL_NOISE}
vec3 gBlockTilt = vec3(0.0);

float blockPitch() {
  return 2.0 * blockHalf.z / max(1.0, floor(2.0 * blockHalf.z / blockLength + 0.5));
}
float blockEdgeZ(float course, float i) {
  float pitch = blockPitch();
  float j = hash3(vec3(course * 1.31 + 0.17, i * 0.79 + 0.43, blockSeed * 0.37 + 2.9)) - 0.5;
  float e = -blockHalf.z + (i + 0.5 * mod(course, 2.0)) * pitch + j * blockLengthVar * pitch;
  if (e + blockHalf.z < 0.4 * pitch) e = -blockHalf.z;
  if (blockHalf.z - e < 0.4 * pitch) e = blockHalf.z;
  return clamp(e, -blockHalf.z, blockHalf.z);
}
// The block of a course at z: its start and end, and its index.
vec3 blockSpan(float course, float z) {
  float i0 = floor((z + blockHalf.z) / blockPitch() - 0.5 * mod(course, 2.0));
  for (float i = i0 - 1.0; i <= i0 + 1.0; i += 1.0) {
    float a = blockEdgeZ(course, i);
    float b = blockEdgeZ(course, i + 1.0);
    if (z >= a && z < b) return vec3(a, b, i);
  }
  return vec3(blockEdgeZ(course, i0), blockEdgeZ(course, i0 + 1.0), i0);
}
float blockRound(vec2 q, vec2 b, float r) {
  r = min(r, 0.45 * min(b.x, b.y));
  vec2 w = abs(q) - b + r;
  return min(max(w.x, w.y), 0.0) + length(max(w, 0.0)) - r;
}
vec3 blockSurface() {
  vec3 n = abs(vBlockN);
  float courseH = 2.0 * blockHalf.y / blockCourses;
  float lastCourse = blockCourses - 1.0;
  float course = clamp(floor((vBlock.y + blockHalf.y) / courseH), 0.0, lastCourse);
  if (n.y > n.x && n.y > n.z) course = vBlock.y > 0.0 ? lastCourse : 0.0;
  float z = n.z > n.x && n.z > n.y ? sign(vBlock.z) * 0.999 * blockHalf.z : vBlock.z;
  vec3 span = blockSpan(course, z);
  // Joint flags (1 where the block side meets another block): x, y at the low and high z; z, w at the low and
  // high y.
  vec4 joint = vec4(span.x > -blockHalf.z + 1e-4 || blockEnds.x > 0.5 ? 1.0 : 0.0, span.y < blockHalf.z - 1e-4 || blockEnds.y > 0.5 ? 1.0 : 0.0,
                    course > 0.0 ? 1.0 : 0.0, course < lastCourse ? 1.0 : 0.0);
  float g = 0.5 * blockGap;
  float z0 = span.x + joint.x * g;
  float z1 = span.y - joint.y * g;
  float y0 = -blockHalf.y + course * courseH + joint.z * g;
  float y1 = -blockHalf.y + (course + 1.0) * courseH - joint.w * g;
  // The face plane: p is the point, lo and hi the block box, axes the view-space directions of p, and sides
  // the joint flags of the box sides (low u, high u, low v, high v).
  vec2 p; vec2 lo; vec2 hi; vec3 au; vec3 av; float up; vec4 sides;
  if (n.y > n.x && n.y > n.z) {
    p = vec2(vBlock.z, vBlock.x); lo = vec2(z0, -blockHalf.x); hi = vec2(z1, blockHalf.x); au = vBlockAZ; av = vBlockAX; up = 1.0;
    sides = vec4(joint.xy, 0.0, 0.0);
  } else if (n.z > n.x) {
    p = vec2(vBlock.x, vBlock.y); lo = vec2(-blockHalf.x, y0); hi = vec2(blockHalf.x, y1); au = vBlockAX; av = vBlockAY;
    up = (vBlock.y - y0) / (y1 - y0);
    sides = vec4(0.0, 0.0, joint.zw);
  } else {
    p = vec2(vBlock.z, vBlock.y); lo = vec2(z0, y0); hi = vec2(z1, y1); au = vBlockAZ; av = vBlockAY;
    up = (vBlock.y - y0) / (y1 - y0);
    sides = joint;
  }
  vec2 b = 0.5 * (hi - lo);
  vec2 q = p - 0.5 * (hi + lo);
  float radius = blockRadius * max(q.x < 0.0 ? sides.x : sides.y, q.y < 0.0 ? sides.z : sides.w);
  float sd = blockRound(q, b, radius);
  vec3 k = vec3(course * 1.7 + 0.3, span.z * 0.61 + 0.9, blockSeed * 0.29 + 4.1);
  float px = max(0.7 * length(fwidth(vBlock)), 1e-5);

  vec3 sp = vBlock * blockScale + k * 7.0;
  float f = fbm3(sp);
  float blotch = smoothstep(0.55, 0.62, f) - 0.8 * (1.0 - smoothstep(0.38, 0.45, f));
  float fine = noise3(sp * 6.0) - 0.5;
  float inner = -sd;
  float worn = smoothstep(0.0, 0.3 * blockEdgeWidth, inner) * (1.0 - smoothstep(0.6 * blockEdgeWidth, blockEdgeWidth, inner));
  worn *= smoothstep(0.4, 0.52, noise3(vec3(q * 25.0, k.x * 3.0 + k.y)));
  float light = 1.0 + blockColorVar * (2.0 * hash3(k + 5.3) - 1.0);
  vec3 c = blockColor * light * (1.0 + blockMottle * blotch + 0.08 * fine + blockEdgeLight * worn) * mix(1.0 - blockBottomDark, 1.03, clamp(up, 0.0, 1.0));
  c = mix(c, blockJointColor, smoothstep(-0.5 * px, 0.5 * px, sd));

  vec2 e = vec2(0.001, 0.0);
  vec2 grad = vec2(blockRound(q + e.xy, b, radius) - blockRound(q - e.xy, b, radius),
                   blockRound(q + e.yx, b, radius) - blockRound(q - e.yx, b, radius)) / (2.0 * e.x);
  float rim = 1.0 - smoothstep(0.0, blockBevel, inner);
  gBlockTilt = (grad.x * au + grad.y * av) * rim * blockBevelStrength * step(sd, 0.0);

  if (blockLines > 0.5) {
    float w = blockLineWidth * max(0.2, 1.0 + blockLineWobble * (2.0 * noise3(vec3(p * blockLineScale, k.y)) - 1.0));
    float line = 1.0 - smoothstep(0.5 * w - 0.75, 0.5 * w + 0.75, abs(sd) / px);
    // No line on a straight side at a real slab edge (the outline draws it); the rounded corners keep theirs.
    float r = min(radius, 0.45 * min(b.x, b.y));
    vec2 m = abs(q) - b + r;
    float onJoint = m.x > m.y ? (q.x < 0.0 ? sides.x : sides.y) : (q.y < 0.0 ? sides.z : sides.w);
    if (m.x > 0.0 && m.y > 0.0) onJoint = 1.0;
    line *= onJoint;
    c = mix(c, blockLineColor, line * blockLineStrength);
  }
  return c;
}
`;
  const colorBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = blockSurface();`;
  const normalBody = /* glsl */ `
#include <normal_fragment_maps>
normal = normalize(normal + gBlockTilt);`;

  globalThis.BLOCK = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader
        .replace('#include <color_fragment>', colorBody)
        .replace('#include <normal_fragment_maps>', normalBody);
    },
  };
})();

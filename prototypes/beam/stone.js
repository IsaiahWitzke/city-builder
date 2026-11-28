(function () {
  // Painted stone for the ridge cap blocks: soft fbm blotches, fine grain, a small lightness change per block,
  // darker toward the bottom, and lighter worn edges.
  const vertexHead = /* glsl */ `
varying vec3 vStone;
`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vStone = position;`;
  const fragmentHead = /* glsl */ `
varying vec3 vStone;
uniform vec3 stoneColor;
uniform float stoneMottle;
uniform float stoneScale;
uniform float stoneEdgeLight;
uniform vec3 stoneOffset;
uniform float stoneLight;
uniform vec3 stoneHalf;
${globalThis.GLSL_NOISE}
vec3 stoneSurface() {
  vec3 p = vStone * stoneScale + stoneOffset;
  float n = fbm3(p);
  float blotch = smoothstep(0.55, 0.62, n) - 0.8 * (1.0 - smoothstep(0.38, 0.45, n));
  float fine = noise3(p * 6.0) - 0.5;
  float up = clamp(vStone.y / stoneHalf.y * 0.5 + 0.5, 0.0, 1.0);
  vec3 f = max(stoneHalf - abs(vStone), 0.0);
  float toEdge = f.x + f.y + f.z - min(min(f.x, f.y), f.z) - max(max(f.x, f.y), f.z);
  float worn = (1.0 - smoothstep(0.01, 0.035, toEdge)) * smoothstep(0.4, 0.5, noise3(p * 3.0));
  return stoneColor * stoneLight * (1.0 + stoneMottle * blotch + 0.08 * fine + stoneEdgeLight * worn) * mix(0.78, 1.04, up);
}
`;
  const colorBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = stoneSurface();`;

  globalThis.STONE = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader.replace('#include <color_fragment>', colorBody);
    },
  };
})();

(function () {
  // Window glass on one quad, only in the shader: the dark room behind, a soft sky reflection that is lighter
  // at the top, 2 light diagonal streaks in each pane, and a darker edge next to the sash and the muntins.
  // The quad lies in its object x/y plane with its center at the origin; glassHalf is its half size, and
  // glassPanes the number of panes across and up (the muntins lie on the pane borders, in front of the glass).
  const vertexHead = /* glsl */ `
varying vec3 vGlass;
`;
  const vertexBody = /* glsl */ `
#include <begin_vertex>
vGlass = position;`;
  const fragmentHead = /* glsl */ `
varying vec3 vGlass;
uniform vec2 glassHalf;
uniform vec2 glassPanes;
uniform vec3 glassDark;
uniform vec3 glassSky;
uniform float glassStreak;
vec3 glassSurface() {
  vec2 u = vGlass.xy / glassHalf * 0.5 + 0.5;
  vec2 pane = fract(u * glassPanes);
  vec3 c = mix(glassDark, glassSky, 0.12 + 0.4 * u.y * u.y);
  float d = pane.x + 0.8 * (1.0 - pane.y);
  float streak = smoothstep(0.5, 0.56, d) * (1.0 - smoothstep(0.72, 0.78, d))
               + 0.6 * smoothstep(0.9, 0.93, d) * (1.0 - smoothstep(1.0, 1.04, d));
  c = mix(c, glassSky * 1.1, streak * glassStreak);
  float edge = min(min(pane.x, 1.0 - pane.x), min(pane.y, 1.0 - pane.y));
  return c * mix(0.7, 1.0, smoothstep(0.0, 0.18, edge));
}
`;
  const colorBody = /* glsl */ `
#include <color_fragment>
diffuseColor.rgb = glassSurface();`;

  globalThis.GLASS = {
    patch(shader, uniforms) {
      Object.assign(shader.uniforms, uniforms);
      shader.vertexShader = vertexHead + '\n' + shader.vertexShader.replace('#include <begin_vertex>', vertexBody);
      shader.fragmentShader = fragmentHead + '\n' + shader.fragmentShader.replace('#include <color_fragment>', colorBody);
    },
  };
})();

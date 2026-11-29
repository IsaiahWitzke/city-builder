(function () {
  // A wood palette from one ramp, for view=woodpalette. Every wood role is a point on the line from fresh (cut wood,
  // light yellow-tan) to weathered (dark gray-brown) in OKLab, so the roles are one family and the lightness steps are
  // even to the eye. Bark is a step past weathered: darker, a little more colored, and turned toward red; the dark
  // (grain strokes, seams, gaps) is weathered with less lightness. `gray` takes chroma out of every role.

  const ROLES = ['sawn', 'end', 'furniture', 'shingle', 'plank', 'frame', 'bark', 'dark'];

  const toLinear = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const toSrgb = (c) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

  function hexToOklab(hex) {
    const [r, g, b] = [1, 3, 5].map((i) => toLinear(parseInt(hex.slice(i, i + 2), 16) / 255));
    const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    return [
      0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
      1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
      0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ];
  }

  function oklabToHex([L, a, b]) {
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
    const rgb = [
      4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
      -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
      -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ];
    return '#' + rgb.map((c) => Math.round(Math.min(1, Math.max(0, toSrgb(Math.max(0, c)))) * 255).toString(16).padStart(2, '0')).join('');
  }

  const toLch = ([L, a, b]) => [L, Math.hypot(a, b), Math.atan2(b, a)];
  const fromLch = ([L, C, h]) => [L, C * Math.cos(h), C * Math.sin(h)];

  // p: { fresh, weathered (hex), gray (0 to 1), sawn, end, furniture, shingle, plank, frame (ramp positions, 0 = fresh,
  // 1 = weathered; sawn boards default to 0 and furniture to 0.15),
  // barkDark (× weathered lightness), barkChroma (× weathered chroma), barkHue (degrees, negative toward red),
  // darkL (× weathered lightness) }. Returns a hex color for each role.
  function ramp(p) {
    const f = hexToOklab(p.fresh);
    const w = hexToOklab(p.weathered);
    const at = (t) => f.map((v, i) => v + (w[i] - v) * t);
    const out = (c) => {
      const [L, C, h] = toLch(c);
      return oklabToHex(fromLch([L, C * (1 - p.gray), h]));
    };
    const [wl, wc, wh] = toLch(w);
    return {
      sawn: out(at(p.sawn ?? 0)),
      end: out(at(p.end)),
      furniture: out(at(p.furniture ?? 0.15)),
      shingle: out(at(p.shingle)),
      plank: out(at(p.plank)),
      frame: out(at(p.frame)),
      bark: out(fromLch([wl * p.barkDark, wc * p.barkChroma, wh + (p.barkHue * Math.PI) / 180])),
      dark: out(fromLch([wl * p.darkL, wc, wh])),
    };
  }

  // The same color with its OKLab lightness moved by dL.
  function shade(hex, dL) {
    const [L, a, b] = hexToOklab(hex);
    return oklabToHex([Math.min(1, Math.max(0, L + dL)), a, b]);
  }

  globalThis.WOODPALETTE = { ROLES, ramp, shade, hexToOklab, oklabToHex };
})();

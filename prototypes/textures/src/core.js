(function () {
  const TX = (globalThis.TX = globalThis.TX || {});

  TX.CLEAR = 'transparent';

  TX.rng = function (seed) {
    let a = seed >>> 0 || 1;
    return function () {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  };

  function rgb(hex) {
    const n = parseInt(hex.slice(1), 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }

  function hex(c) {
    return '#' + c.map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
  }

  TX.rgba = function (color) {
    return color === TX.CLEAR ? [0, 0, 0, 0] : [...rgb(color), 255];
  };

  TX.shade = function (color, amount) {
    const target = amount < 0 ? 0 : 255;
    const t = Math.min(1, Math.abs(amount));
    return hex(rgb(color).map((v) => v + (target - v) * t));
  };

  TX.mix = function (a, b, t) {
    const ca = rgb(a);
    const cb = rgb(b);
    return hex(ca.map((v, i) => v + (cb[i] - v) * t));
  };

  TX.vary = function (rand, shades, variation, steps = 2) {
    const base = shades[Math.floor(rand() * shades.length)];
    const level = Math.round((rand() * 2 - 1) * steps) / steps;
    return TX.shade(base, level * variation);
  };

  TX.segments = function (list) {
    return list.filter((s) => s.size > 0.0001);
  };

  // `cols` and `rows` are segments ({size, ...tags}, sizes in cm). `paint(col, row, i, j)` returns a color.
  TX.grid = function (name, cols, rows, paint) {
    cols = TX.segments(cols);
    rows = TX.segments(rows);
    const palette = [];
    const cells = [];
    rows.forEach((row, j) =>
      cols.forEach((col, i) => {
        const color = paint(col, row, i, j);
        let index = palette.indexOf(color);
        if (index < 0) {
          index = palette.length;
          palette.push(color);
        }
        cells.push(index);
      })
    );
    return { name, cols: cols.map((c) => c.size), rows: rows.map((r) => r.size), palette, cells };
  };

  TX.size = function (tex) {
    const sum = (a) => a.reduce((x, y) => x + y, 0);
    return { width: sum(tex.cols), height: sum(tex.rows) };
  };

  // Pixel edges for segments of these sizes over `total` pixels. Every segment gets at least 1 pixel, so
  // thin lines never disappear.
  TX.edges = function (sizes, total) {
    const n = sizes.length;
    total = Math.max(total, n);
    const sum = sizes.reduce((a, b) => a + b, 0);
    const e = [0];
    let acc = 0;
    for (const s of sizes) {
      acc += s;
      e.push(Math.round((acc / sum) * total));
    }
    for (let k = 1; k <= n; k++) e[k] = Math.max(e[k], e[k - 1] + 1);
    e[n] = total;
    for (let k = n - 1; k >= 1; k--) e[k] = Math.min(e[k], e[k + 1] - 1);
    return e;
  };

  function pixels(tex, xs, ys) {
    const width = xs[xs.length - 1];
    const height = ys[ys.length - 1];
    const data = new Uint8ClampedArray(width * height * 4);
    const colors = tex.palette.map(TX.rgba);
    const n = tex.cols.length;
    for (let j = 0; j < tex.rows.length; j++) {
      for (let i = 0; i < n; i++) {
        const c = colors[tex.cells[j * n + i]];
        for (let y = ys[j]; y < ys[j + 1]; y++) {
          for (let x = xs[i]; x < xs[i + 1]; x++) data.set(c, (y * width + x) * 4);
        }
      }
    }
    return { width, height, data, xs, ys };
  }

  TX.bake = function (tex, texelsPerMeter) {
    const { width, height } = TX.size(tex);
    const xs = TX.edges(tex.cols, Math.round((width / 100) * texelsPerMeter));
    const ys = TX.edges(tex.rows, Math.round((height / 100) * texelsPerMeter));
    return pixels(tex, xs, ys);
  };

  TX.compact = function (tex) {
    const xs = tex.cols.map((_, i) => i).concat(tex.cols.length);
    const ys = tex.rows.map((_, j) => j).concat(tex.rows.length);
    return pixels(tex, xs, ys);
  };

  TX.compactJson = function (tex) {
    return { name: tex.name, unit: 'cm', cols: tex.cols, rows: tex.rows, palette: tex.palette, cells: tex.cells };
  };
})();

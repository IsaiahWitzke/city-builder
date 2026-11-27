(function () {
  const TX = globalThis.TX;

  const ROOF_RISE = 3;
  const OVERHANG = 0.35;
  const EAVE_DROP = 0.25;
  const FORESHORTEN = Math.SQRT1_2;

  function pattern(ctx, image, scaleX, scaleY, x, y) {
    const p = ctx.createPattern(image, 'repeat');
    p.setTransform(new DOMMatrix().translate(x, y).scale(scaleX, scaleY));
    return p;
  }

  function panels(ctx, built, layout, left, ground, s) {
    const win = built.window;
    const panelW = (win.size.width / 100) * s;
    const panelH = (win.size.height / 100) * s;
    layout.forEach((row, storey) =>
      row.forEach((kind, i) => ctx.drawImage(built[kind].canvas, left + i * panelW, ground - (storey + 1) * panelH, panelW, panelH))
    );
  }

  function row0(layout) {
    return layout[0].length;
  }

  function eaveHouse(ctx, built, wall, tpm, left, ground, s) {
    const layout = [
      ['window', 'window', 'door', 'window', 'window'],
      ['window', 'window', 'window', 'window', 'window'],
    ];
    const win = built.window.size;
    const w = (row0(layout) * win.width * s) / 100;
    const h = (layout.length * win.height * s) / 100;
    const k = s / tpm;
    ctx.fillStyle = pattern(ctx, built[wall].canvas, k, k, left, ground);
    ctx.fillRect(left, ground - h, w, h);
    panels(ctx, built, layout, left, ground, s);

    const top = ground - h;
    const roofBottom = top + EAVE_DROP * s;
    const roofTop = top - ROOF_RISE * s;
    const x0 = left - OVERHANG * s;
    const x1 = left + w + OVERHANG * s;
    ctx.fillStyle = 'rgba(0,0,0,0.28)';
    ctx.fillRect(left, roofBottom, w, 0.2 * s);
    ctx.fillStyle = pattern(ctx, built.roof.canvas, k, k * FORESHORTEN, x0, roofBottom);
    ctx.fillRect(x0, roofTop, x1 - x0, roofBottom - roofTop);
    const line = built.roof.params.lineColor;
    ctx.fillStyle = line;
    ctx.fillRect(x0, roofTop - 0.12 * s, x1 - x0, 0.12 * s);
    ctx.strokeStyle = line;
    ctx.lineWidth = 2;
    ctx.strokeRect(x0, roofTop - 0.12 * s, x1 - x0, roofBottom - roofTop + 0.12 * s);
    return w;
  }

  function gableHouse(ctx, built, wall, tpm, left, ground, s) {
    const layout = [
      ['door', 'window', 'window'],
      ['window', 'window', 'window'],
    ];
    const win = built.window.size;
    const w = (row0(layout) * win.width * s) / 100;
    const h = (layout.length * win.height * s) / 100;
    const top = ground - h;
    const apex = top - ROOF_RISE * s;
    const k = s / tpm;
    ctx.fillStyle = pattern(ctx, built[wall].canvas, k, k, left, ground);
    ctx.beginPath();
    ctx.moveTo(left, ground);
    ctx.lineTo(left, top);
    ctx.lineTo(left + w / 2, apex);
    ctx.lineTo(left + w, top);
    ctx.lineTo(left + w, ground);
    ctx.closePath();
    ctx.fill();
    panels(ctx, built, layout, left, ground, s);

    const slope = (ROOF_RISE * s) / (w / 2);
    const ox = OVERHANG * s;
    const band = 0.32 * s;
    const p = built.roof.params;
    ctx.beginPath();
    ctx.moveTo(left - ox, top + ox * slope);
    ctx.lineTo(left + w / 2, apex);
    ctx.lineTo(left + w + ox, top + ox * slope);
    ctx.lineJoin = 'miter';
    ctx.lineWidth = band;
    ctx.strokeStyle = p.tile2;
    ctx.stroke();
    ctx.lineWidth = band * 0.25;
    ctx.strokeStyle = p.lineColor;
    ctx.translate(0, -band * 0.45);
    ctx.stroke();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    return w;
  }

  TX.drawHouse = function (canvas, built, settings) {
    const ctx = canvas.getContext('2d');
    const W = canvas.width;
    const H = canvas.height;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.imageSmoothingEnabled = false;
    const sky = ctx.createLinearGradient(0, 0, 0, H);
    sky.addColorStop(0, '#bcd6ea');
    sky.addColorStop(1, '#e8eef2');
    ctx.fillStyle = sky;
    ctx.fillRect(0, 0, W, H);

    const win = built.window.size;
    const houseA = (5 * win.width) / 100;
    const houseB = (3 * win.width) / 100;
    const tall = (2 * win.height) / 100 + ROOF_RISE + 0.6;
    const s = Math.min((W - 40) / (houseA + houseB + 2 * OVERHANG + 2.5), (H - 50) / tall);
    const ground = H - 34;
    const left = (W - (houseA + houseB + 2.5) * s) / 2;

    ctx.fillStyle = '#9db27a';
    ctx.fillRect(0, ground, W, H - ground);
    ctx.fillStyle = '#c9bda5';
    ctx.fillRect(0, ground, W, 6);

    eaveHouse(ctx, built, settings.wallA, settings.tpm, left, ground, s);
    gableHouse(ctx, built, settings.wallB, settings.tpm, left + (houseA + 2.5) * s, ground, s);
  };
})();

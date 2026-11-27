(function () {
  const TX = globalThis.TX;
  const STORE = 'city-builder-textures-v1';
  const WALLS = TX.generators.filter((g) => g.kind === 'wall').map((g) => g.id);
  const $ = (id) => document.getElementById(id);

  function presetParams(preset) {
    const out = {};
    for (const g of TX.generators) out[g.id] = { ...g.defaults, ...((TX.presets[preset] || {})[g.id] || {}) };
    return out;
  }

  function initialState() {
    const url = new URLSearchParams(location.search);
    const base = { tab: 'brick', tpm: 128, preset: 'warm', grid: false, wallA: 'brick', wallB: 'plaster' };
    if ([...url.keys()].length === 0) {
      try {
        const saved = JSON.parse(localStorage.getItem(STORE));
        if (saved && saved.params) return merge(saved);
      } catch (e) {}
      return { ...base, params: presetParams(base.preset) };
    }
    const s = { ...base, preset: url.get('preset') || base.preset };
    if (url.get('tab')) s.tab = url.get('tab');
    if (url.get('tpm')) s.tpm = Number(url.get('tpm'));
    if (url.get('grid')) s.grid = url.get('grid') === '1';
    if (url.get('wallA')) s.wallA = url.get('wallA');
    if (url.get('wallB')) s.wallB = url.get('wallB');
    s.params = presetParams(s.preset);
    return s;
  }

  function merge(saved) {
    const params = presetParams(saved.preset || 'warm');
    for (const id in params) Object.assign(params[id], (saved.params || {})[id] || {});
    return { tab: 'brick', tpm: 128, grid: false, wallA: 'brick', wallB: 'plaster', ...saved, params };
  }

  let state = initialState();
  let built = {};

  function save() {
    try {
      localStorage.setItem(STORE, JSON.stringify(state));
    } catch (e) {}
  }

  function toCanvas(px) {
    const c = document.createElement('canvas');
    c.width = px.width;
    c.height = px.height;
    c.getContext('2d').putImageData(new ImageData(px.data, px.width, px.height), 0, 0);
    return c;
  }

  function buildAll() {
    built = {};
    for (const g of TX.generators) {
      const params = state.params[g.id];
      const tex = g.build(params);
      const baked = TX.bake(tex, state.tpm);
      built[g.id] = { tex, params, baked, size: TX.size(tex), canvas: toCanvas(baked) };
    }
  }

  function checker(ctx, w, h) {
    const n = 12;
    for (let y = 0; y < h; y += n) for (let x = 0; x < w; x += n) {
      ctx.fillStyle = (x / n + y / n) % 2 ? '#d9d9d9' : '#f2f2f2';
      ctx.fillRect(x, y, n, n);
    }
  }

  function drawSingle() {
    const b = built[state.tab];
    const canvas = $('single');
    const ctx = canvas.getContext('2d');
    ctx.imageSmoothingEnabled = false;
    checker(ctx, canvas.width, canvas.height);
    const scale = Math.min(canvas.width / b.baked.width, canvas.height / b.baked.height);
    const w = b.baked.width * scale;
    const h = b.baked.height * scale;
    const ox = (canvas.width - w) / 2;
    const oy = (canvas.height - h) / 2;
    ctx.drawImage(b.canvas, ox, oy, w, h);
    if (state.grid) {
      ctx.strokeStyle = 'rgba(0, 220, 255, 0.85)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      for (const x of b.baked.xs) {
        ctx.moveTo(Math.round(ox + x * scale) + 0.5, oy);
        ctx.lineTo(Math.round(ox + x * scale) + 0.5, oy + h);
      }
      for (const y of b.baked.ys) {
        ctx.moveTo(ox, Math.round(oy + y * scale) + 0.5);
        ctx.lineTo(ox + w, Math.round(oy + y * scale) + 0.5);
      }
      ctx.stroke();
    }
  }

  function drawTiled() {
    const b = built[state.tab];
    const canvas = $('tiled');
    const ctx = canvas.getContext('2d');
    ctx.imageSmoothingEnabled = false;
    checker(ctx, canvas.width, canvas.height);
    const scale = Math.min(canvas.width / (3 * b.baked.width), canvas.height / (3 * b.baked.height));
    const w = b.baked.width * scale;
    const h = b.baked.height * scale;
    const ox = (canvas.width - 3 * w) / 2;
    const oy = (canvas.height - 3 * h) / 2;
    const fill = ctx.createPattern(b.canvas, 'repeat');
    fill.setTransform(new DOMMatrix().translate(ox, oy).scale(scale));
    ctx.fillStyle = fill;
    ctx.fillRect(ox, oy, 3 * w, 3 * h);
  }

  function drawInfo() {
    const b = built[state.tab];
    $('info').textContent = `${b.tex.cols.length} × ${b.tex.rows.length} logical pixels, ${b.tex.palette.length} colors. ` +
      `Size ${round(b.size.width)} × ${round(b.size.height)} cm. Baked ${b.baked.width} × ${b.baked.height} px at ${state.tpm} texels per meter.`;
    const swatches = $('palette');
    swatches.innerHTML = '';
    for (const c of b.tex.palette) {
      const d = document.createElement('div');
      d.className = 'swatch' + (c === TX.CLEAR ? ' clear' : '');
      d.style.background = c === TX.CLEAR ? '' : c;
      d.title = c;
      swatches.appendChild(d);
    }
  }

  const round = (v) => Math.round(v * 10) / 10;

  function render() {
    buildAll();
    drawSingle();
    drawTiled();
    drawInfo();
    TX.drawHouse($('house'), built, state);
  }

  function field(label, input, value) {
    const row = document.createElement('label');
    row.className = 'field';
    const name = document.createElement('span');
    name.textContent = label;
    row.appendChild(name);
    row.appendChild(input);
    if (value) row.appendChild(value);
    return row;
  }

  function control(spec, get, set) {
    let input;
    let value;
    if (spec.type === 'range') {
      input = document.createElement('input');
      input.type = 'range';
      Object.assign(input, { min: spec.min, max: spec.max, step: spec.step, value: get() });
      value = document.createElement('output');
      value.textContent = get();
      input.addEventListener('input', () => {
        value.textContent = input.value;
        set(Number(input.value));
      });
    } else if (spec.type === 'color') {
      input = document.createElement('input');
      input.type = 'color';
      input.value = get();
      input.addEventListener('input', () => set(input.value));
    } else if (spec.type === 'check') {
      input = document.createElement('input');
      input.type = 'checkbox';
      input.checked = get();
      input.addEventListener('change', () => set(input.checked));
    } else {
      input = document.createElement('select');
      for (const o of spec.options) input.add(new Option(o.label || o, o.value || o));
      input.value = get();
      input.addEventListener('change', () => set(input.value));
    }
    return field(spec.label, input, value);
  }

  function update() {
    save();
    render();
  }

  function buildGlobal() {
    const box = $('global');
    box.innerHTML = '';
    const presets = Object.keys(TX.presets);
    box.appendChild(control({ label: 'Palette preset', type: 'select', options: presets }, () => state.preset, (v) => {
      state.preset = v;
      state.params = presetParams(v);
      buildControls();
      update();
    }));
    box.appendChild(control({ label: 'Texels per meter', type: 'range', min: 16, max: 512, step: 16 }, () => state.tpm, (v) => ((state.tpm = v), update())));
    box.appendChild(control({ label: 'Show logical pixels', type: 'check' }, () => state.grid, (v) => ((state.grid = v), update())));
    const walls = WALLS.map((id) => ({ value: id, label: TX.generator(id).label }));
    box.appendChild(control({ label: 'Left house wall', type: 'select', options: walls }, () => state.wallA, (v) => ((state.wallA = v), update())));
    box.appendChild(control({ label: 'Right house wall', type: 'select', options: walls }, () => state.wallB, (v) => ((state.wallB = v), update())));
  }

  function buildTabs() {
    const tabs = $('tabs');
    tabs.innerHTML = '';
    for (const g of TX.generators) {
      const b = document.createElement('button');
      b.textContent = g.label;
      b.className = g.id === state.tab ? 'active' : '';
      b.addEventListener('click', () => {
        state.tab = g.id;
        buildControls();
        update();
      });
      tabs.appendChild(b);
    }
  }

  function buildControls() {
    buildGlobal();
    buildTabs();
    const g = TX.generator(state.tab);
    $('title').textContent = g.label;
    const box = $('params');
    box.innerHTML = '';
    for (const spec of g.params) {
      box.appendChild(control(spec, () => state.params[g.id][spec.key], (v) => ((state.params[g.id][spec.key] = v), update())));
    }
  }

  function download(name, blob) {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.download = name;
    a.href = url;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  }

  const png = (canvas, name) => new Promise((done) => canvas.toBlob((b) => (download(name, b), done())));
  const json = (data, name) => download(name, new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' }));
  const pause = () => new Promise((r) => setTimeout(r, 250));

  async function saveTexture(id) {
    const b = built[id];
    await png(b.canvas, `${id}.png`);
    await pause();
    await png(toCanvas(TX.compact(b.tex)), `${id}-compact.png`);
    await pause();
    json(TX.compactJson(b.tex), `${id}-compact.json`);
  }

  function wireButtons() {
    $('save-png').addEventListener('click', () => png(built[state.tab].canvas, `${state.tab}.png`));
    $('save-compact').addEventListener('click', async () => {
      await png(toCanvas(TX.compact(built[state.tab].tex)), `${state.tab}-compact.png`);
      await pause();
      json(TX.compactJson(built[state.tab].tex), `${state.tab}-compact.json`);
    });
    $('save-all').addEventListener('click', async () => {
      for (const g of TX.generators) {
        await saveTexture(g.id);
        await pause();
      }
    });
    $('save-settings').addEventListener('click', () => json(state, 'texture-settings.json'));
    $('load-settings').addEventListener('click', () => $('settings-file').click());
    $('settings-file').addEventListener('change', async (e) => {
      const file = e.target.files[0];
      if (!file) return;
      state = merge(JSON.parse(await file.text()));
      buildControls();
      update();
    });
    $('reset').addEventListener('click', () => {
      state.params[state.tab] = presetParams(state.preset)[state.tab];
      buildControls();
      update();
    });
  }

  const shot = new URLSearchParams(location.search).get('shot');
  if (shot) document.body.classList.add('shot', 'shot-' + shot);
  buildControls();
  wireButtons();
  render();
})();

(function () {
  const TX = globalThis.TX;
  const { grid, rng, vary, shade, CLEAR } = TX;

  const range = (key, label, min, max, step = 1) => ({ key, label, type: 'range', min, max, step });
  const color = (key, label) => ({ key, label, type: 'color' });
  const check = (key, label) => ({ key, label, type: 'check' });
  const select = (key, label, options) => ({ key, label, type: 'select', options });
  const seed = range('seed', 'Seed', 1, 99);

  function courseCols(across, unit, joint, offset) {
    const cols = [];
    for (let k = 0; k < across; k++) {
      if (offset) {
        cols.push({ size: joint, joint: 0, k }, { size: unit / 2 - joint, k, half: 0 }, { size: joint, joint: 1, k }, { size: unit / 2 - joint, k, half: 1 });
      } else {
        cols.push({ size: joint, joint: 0, k }, { size: unit - joint, k, half: 0 });
      }
    }
    return cols;
  }

  // The unit (brick or tile) that a column belongs to in a course, or null on a joint. Odd courses of an
  // offset bond have their joints in the middle of the units of even courses.
  function unitAt(col, odd, across) {
    if (!odd) return col.joint === 0 ? null : col.k;
    if (col.joint === 1) return null;
    if (col.joint === 0 || col.half === 0) return (col.k - 1 + across) % across;
    return col.k;
  }

  function table(rand, rows, cols, pick) {
    return Array.from({ length: rows }, () => Array.from({ length: cols }, () => pick(rand)));
  }

  const brick = {
    id: 'brick',
    label: 'Brick',
    kind: 'wall',
    params: [
      range('brickW', 'Brick width (cm)', 10, 80),
      range('brickH', 'Brick height (cm)', 4, 40),
      range('joint', 'Joint (cm)', 0.5, 8, 0.5),
      range('across', 'Bricks across', 1, 8),
      range('courses', 'Courses', 2, 16, 2),
      select('bond', 'Bond', ['running', 'stack']),
      check('bevel', 'Light top edge'),
      range('bevelSize', 'Top edge (cm)', 0.5, 6, 0.5),
      color('brick1', 'Brick 1'),
      color('brick2', 'Brick 2'),
      color('brick3', 'Brick 3'),
      color('jointColor', 'Joint'),
      range('variation', 'Variation', 0, 0.5, 0.01),
      seed,
    ],
    defaults: { brickW: 40, brickH: 14, joint: 2.5, across: 4, courses: 8, bond: 'running', bevel: true, bevelSize: 1.5, brick1: '#b5523b', brick2: '#9e4330', brick3: '#c76a4c', jointColor: '#4a2a22', variation: 0.12, seed: 1 },
    build(p) {
      const offset = p.bond === 'running';
      const colors = table(rng(p.seed), p.courses, p.across, (r) => vary(r, [p.brick1, p.brick2, p.brick3], p.variation));
      const bevel = p.bevel ? Math.min(p.bevelSize, p.brickH / 2) : 0;
      const rows = [];
      for (let c = 0; c < p.courses; c++) {
        rows.push({ size: p.joint, joint: true, c }, { size: bevel, bevel: true, c }, { size: p.brickH - bevel, c });
      }
      return grid('brick', courseCols(p.across, p.brickW + p.joint, p.joint, offset), rows, (col, row) => {
        if (row.joint) return p.jointColor;
        const id = unitAt(col, offset && row.c % 2 === 1, p.across);
        if (id === null) return p.jointColor;
        const c = colors[row.c][id];
        return row.bevel ? shade(c, 0.22) : c;
      });
    },
  };

  const roof = {
    id: 'roof',
    label: 'Roof tiles',
    kind: 'roof',
    params: [
      range('tileW', 'Tile width (cm)', 10, 80),
      range('tileH', 'Tile height (cm)', 8, 60),
      range('line', 'Outline (cm)', 0.5, 8, 0.5),
      range('curve', 'Curve sides (cm)', 0, 15, 0.5),
      range('shadow', 'Overlap shadow (cm)', 0, 15, 0.5),
      range('shadowAmount', 'Shadow darkness', 0, 0.8, 0.01),
      check('highlight', 'Light lower lip'),
      range('across', 'Tiles across', 1, 8),
      range('courses', 'Courses', 2, 12, 2),
      check('offset', 'Offset rows'),
      color('tile1', 'Tile 1'),
      color('tile2', 'Tile 2'),
      color('tile3', 'Tile 3'),
      color('lineColor', 'Outline'),
      range('variation', 'Variation', 0, 0.5, 0.01),
      seed,
    ],
    defaults: { tileW: 24, tileH: 24, line: 2, curve: 4, shadow: 5, shadowAmount: 0.35, highlight: true, across: 5, courses: 6, offset: true, tile1: '#d9773a', tile2: '#c6602b', tile3: '#e88e4f', lineColor: '#5a2614', variation: 0.1, seed: 2 },
    build(p) {
      const colors = table(rng(p.seed), p.courses, p.across, (r) => vary(r, [p.tile1, p.tile2, p.tile3], p.variation));
      const total = p.across * p.tileW;
      const curve = Math.min(p.curve, (p.tileW - p.line) / 3);
      const shifts = p.offset ? [0, p.tileW / 2] : [0];
      const marks = [0, total];
      for (const o of shifts) {
        for (let k = 0; k < p.across; k++) {
          for (const u of [0, p.line, p.line + curve, p.tileW - curve]) marks.push((k * p.tileW + o + u) % total);
        }
      }
      const edges = [...new Set(marks.map((m) => Math.round(m * 1000) / 1000))].sort((a, b) => a - b);
      const cols = edges.slice(1).map((x, i) => ({ size: x - edges[i], mid: (x + edges[i]) / 2 }));
      const lip = p.highlight ? 1.5 : 0;
      const rows = [];
      for (let c = 0; c < p.courses; c++) {
        const body = Math.max(1, p.tileH - p.shadow - lip - p.line);
        rows.push({ size: p.shadow, shadow: true, c }, { size: body, c }, { size: lip, lip: true, c }, { size: p.line, line: true, c });
      }
      return grid('roof', cols, rows, (col, row) => {
        if (row.line) return p.lineColor;
        const local = (col.mid - shifts[row.c % shifts.length] + total) % total;
        const k = Math.floor(local / p.tileW);
        const u = local - k * p.tileW;
        if (u < p.line) return p.lineColor;
        let c = colors[row.c][k];
        if (u < p.line + curve) c = shade(c, 0.18);
        else if (u > p.tileW - curve) c = shade(c, -0.18);
        if (row.shadow) return shade(c, -p.shadowAmount);
        return row.lip ? shade(c, 0.25) : c;
      });
    },
  };

  const plaster = {
    id: 'plaster',
    label: 'Plaster',
    kind: 'wall',
    params: [
      range('width', 'Panel width (cm)', 50, 300, 5),
      range('height', 'Panel height (cm)', 50, 400, 5),
      check('trim', 'Panel outline'),
      range('edge', 'Outline (cm)', 0.5, 8, 0.5),
      range('blocksX', 'Blocks across', 1, 8),
      range('blocksY', 'Blocks down', 1, 8),
      color('base', 'Plaster 1'),
      color('base2', 'Plaster 2'),
      color('edgeColor', 'Outline'),
      range('variation', 'Variation', 0, 0.3, 0.005),
      seed,
    ],
    defaults: { width: 150, height: 300, trim: true, edge: 2, blocksX: 3, blocksY: 4, base: '#efe2c8', base2: '#ecdcc0', edgeColor: '#8f7b62', variation: 0.03, seed: 3 },
    build(p) {
      const colors = table(rng(p.seed), p.blocksY, p.blocksX, (r) => vary(r, [p.base, p.base2], p.variation));
      const edge = p.trim ? p.edge : 0;
      const blocks = (total, count) => Array.from({ length: count }, (_, b) => ({ size: (total - edge) / count, b }));
      const cols = [{ size: edge, edge: true }, ...blocks(p.width, p.blocksX)];
      const rows = [{ size: edge, edge: true }, ...blocks(p.height, p.blocksY)];
      return grid('plaster', cols, rows, (col, row) => (col.edge || row.edge ? p.edgeColor : colors[row.b][col.b]));
    },
  };

  function frameAxis(total, beam, outline, count) {
    const fill = (total - beam * (count + 1) - outline * 2 * (count + 1)) / (count + 1);
    const segs = [{ size: beam / 2, beam: 0 }, { size: outline, outline: true }];
    for (let r = 0; r <= count; r++) {
      segs.push({ size: fill, fill: r });
      if (r < count) segs.push({ size: outline, outline: true }, { size: beam, beam: r + 1 }, { size: outline, outline: true });
    }
    segs.push({ size: outline, outline: true }, { size: beam / 2, beam: 0 });
    return segs;
  }

  const timber = {
    id: 'timber',
    label: 'Timber framing',
    kind: 'wall',
    params: [
      range('width', 'Panel width (cm)', 50, 300, 5),
      range('height', 'Panel height (cm)', 50, 400, 5),
      range('beam', 'Beam (cm)', 4, 40),
      range('posts', 'Inner posts', 0, 4),
      range('rails', 'Inner rails', 0, 4),
      range('outline', 'Outline (cm)', 0, 6, 0.5),
      color('beamColor', 'Beam 1'),
      color('beam2', 'Beam 2'),
      range('beamVar', 'Beam variation', 0, 0.4, 0.01),
      color('infill', 'Infill 1'),
      color('infill2', 'Infill 2'),
      range('infillVar', 'Infill variation', 0, 0.3, 0.005),
      color('outlineColor', 'Outline'),
      seed,
    ],
    defaults: { width: 150, height: 300, beam: 14, posts: 1, rails: 1, outline: 1.5, beamColor: '#4d3222', beam2: '#5c3d29', beamVar: 0.08, infill: '#f0e6d0', infill2: '#e9dcc0', infillVar: 0.03, outlineColor: '#2b1a10', seed: 4 },
    build(p) {
      const rand = rng(p.seed);
      const beams = (n) => Array.from({ length: n }, () => vary(rand, [p.beamColor, p.beam2], p.beamVar));
      const posts = beams(p.posts + 1);
      const rails = beams(p.rails + 1);
      const fills = table(rand, p.rails + 1, p.posts + 1, (r) => vary(r, [p.infill, p.infill2], p.infillVar));
      const cols = frameAxis(p.width, p.beam, p.outline, p.posts);
      const rows = frameAxis(p.height, p.beam, p.outline, p.rails);
      return grid('timber', cols, rows, (col, row) => {
        const post = col.beam !== undefined;
        const rail = row.beam !== undefined;
        if (post && rail) return row.beam === 0 ? rails[0] : posts[col.beam];
        if (post) return posts[col.beam];
        if (rail) return rails[row.beam];
        if (col.outline || row.outline) return p.outlineColor;
        return fills[row.fill][col.fill];
      });
    },
  };

  function panes(count, total, divider, light, z = 'glass') {
    const pane = (total - divider * (count - 1)) / count;
    const segs = [];
    for (let k = 0; k < count; k++) {
      segs.push({ size: light, z: 'light' }, { size: pane - light, z });
      if (k < count - 1) segs.push({ size: divider, z: 'frame' });
    }
    return segs;
  }

  const window_ = {
    id: 'window',
    label: 'Window',
    kind: 'panel',
    params: [
      range('panelW', 'Panel width (cm)', 60, 300, 5),
      range('panelH', 'Panel height (cm)', 100, 400, 5),
      range('windowW', 'Window width (cm)', 30, 200, 1),
      range('windowH', 'Window height (cm)', 30, 250, 1),
      range('sillHeight', 'Sill height (cm)', 10, 200, 1),
      range('frame', 'Frame (cm)', 1, 20, 0.5),
      range('mullion', 'Bars (cm)', 0.5, 12, 0.5),
      range('panesX', 'Panes across', 1, 4),
      range('panesY', 'Panes down', 1, 5),
      range('outline', 'Outline (cm)', 0, 6, 0.5),
      range('sill', 'Sill (cm)', 0, 20, 0.5),
      range('sillOut', 'Sill reach (cm)', 0, 30, 0.5),
      check('highlight', 'Glass highlight'),
      range('highlightSize', 'Highlight (cm)', 0.5, 10, 0.5),
      check('shutters', 'Shutters'),
      range('shutterW', 'Shutter width (cm)', 5, 60, 1),
      color('frameColor', 'Frame'),
      color('glass', 'Glass'),
      color('glassLight', 'Glass highlight'),
      color('sillColor', 'Sill'),
      color('shutterColor', 'Shutter'),
      color('outlineColor', 'Outline'),
    ],
    defaults: { panelW: 150, panelH: 300, windowW: 80, windowH: 130, sillHeight: 95, frame: 6, mullion: 4, panesX: 2, panesY: 3, outline: 1.5, sill: 7, sillOut: 6, highlight: true, highlightSize: 3, shutters: true, shutterW: 30, frameColor: '#f3eee2', glass: '#2e4660', glassLight: '#6d8fae', sillColor: '#d6cdbb', shutterColor: '#4f7a5a', outlineColor: '#2f2f33' },
    build(p) {
      const light = p.highlight ? p.highlightSize : 0;
      const side = (p.panelW - p.windowW) / 2 - p.outline;
      const shutter = p.shutters ? p.shutterW : 0;
      const outer = side - Math.max(p.sillOut, shutter);
      const near = p.shutters
        ? [{ size: Math.max(0, shutter - p.sillOut), z: 'shutter' }, { size: p.sillOut, z: 'shutter', reach: true }]
        : [{ size: p.sillOut, z: 'wall', reach: true }];
      const inner = panes(p.panesX, p.windowW - 2 * p.frame, p.mullion, light);
      const cols = [{ size: outer, z: 'wall' }, ...near, { size: p.outline, z: 'outline' }, { size: p.frame, z: 'frame' }, ...inner, { size: p.frame, z: 'frame' }, { size: p.outline, z: 'outline' }, ...near.slice().reverse(), { size: outer, z: 'wall' }];
      const top = p.panelH - p.sillHeight - p.windowH - p.outline;
      const rows = [
        { size: top, z: 'wall' },
        { size: p.outline, z: 'outline' },
        { size: p.frame, z: 'frame' },
        ...panes(p.panesY, p.windowH - 2 * p.frame, p.mullion, light),
        { size: p.frame, z: 'frame' },
        { size: p.sill, z: 'sill' },
        { size: p.outline, z: 'sillOutline' },
        { size: p.sillHeight - p.sill - p.outline, z: 'wall' },
      ];
      const inWindow = (c) => ['outline', 'frame', 'light', 'glass'].includes(c.z);
      return grid('window', cols, rows, (c, r) => {
        if (r.z === 'wall') return CLEAR;
        if (r.z === 'sill' || r.z === 'sillOutline') return inWindow(c) || c.reach ? (r.z === 'sill' ? p.sillColor : p.outlineColor) : CLEAR;
        if (c.z === 'wall') return CLEAR;
        if (c.z === 'shutter') return r.z === 'outline' ? shade(p.shutterColor, -0.35) : p.shutterColor;
        if (c.z === 'outline' || r.z === 'outline') return p.outlineColor;
        if (c.z === 'frame' || r.z === 'frame') return p.frameColor;
        if (c.z === 'light' || r.z === 'light') return p.glassLight;
        return p.glass;
      });
    },
  };

  const door = {
    id: 'door',
    label: 'Door',
    kind: 'panel',
    params: [
      range('panelW', 'Panel width (cm)', 60, 300, 5),
      range('panelH', 'Panel height (cm)', 100, 400, 5),
      range('doorW', 'Door width (cm)', 40, 200, 1),
      range('doorH', 'Door height (cm)', 100, 300, 1),
      range('frame', 'Frame (cm)', 1, 20, 0.5),
      range('planks', 'Planks', 1, 8),
      range('plankLine', 'Plank line (cm)', 0.5, 6, 0.5),
      range('knob', 'Knob (cm)', 1, 12, 0.5),
      range('knobHeight', 'Knob height (cm)', 40, 200, 1),
      range('outline', 'Outline (cm)', 0, 6, 0.5),
      range('step', 'Step (cm)', 0, 30, 0.5),
      range('stepOut', 'Step reach (cm)', 0, 40, 0.5),
      color('door1', 'Door 1'),
      color('door2', 'Door 2'),
      range('doorVar', 'Plank variation', 0, 0.4, 0.01),
      color('frameColor', 'Frame'),
      color('knobColor', 'Knob'),
      color('stepColor', 'Step'),
      color('outlineColor', 'Outline'),
      seed,
    ],
    defaults: { panelW: 150, panelH: 300, doorW: 90, doorH: 215, frame: 7, planks: 4, plankLine: 1.5, knob: 5, knobHeight: 100, outline: 1.5, step: 8, stepOut: 10, door1: '#6e4127', door2: '#7d4b2e', doorVar: 0.08, frameColor: '#e9e2d2', knobColor: '#d8b65a', stepColor: '#b9b2a3', outlineColor: '#2b1d14', seed: 6 },
    build(p) {
      const rand = rng(p.seed);
      const plankColors = Array.from({ length: p.planks }, () => vary(rand, [p.door1, p.door2], p.doorVar));
      const wall = (p.panelW - p.doorW) / 2 - p.outline;
      const area = p.doorW - 2 * p.frame;
      const plankW = (area - p.plankLine * (p.planks - 1)) / p.planks;
      const knobX = area * 0.82;
      const planks = [];
      let x = 0;
      for (let k = 0; k < p.planks; k++) {
        if (knobX - p.knob / 2 > x && knobX + p.knob / 2 < x + plankW) {
          planks.push({ size: knobX - p.knob / 2 - x, z: 'plank', k }, { size: p.knob, z: 'plank', k, knob: true }, { size: x + plankW - knobX - p.knob / 2, z: 'plank', k });
        } else {
          planks.push({ size: plankW, z: 'plank', k });
        }
        x += plankW;
        if (k < p.planks - 1) {
          planks.push({ size: p.plankLine, z: 'line' });
          x += p.plankLine;
        }
      }
      const cols = [{ size: wall - p.stepOut, z: 'wall' }, { size: p.stepOut, z: 'wall', reach: true }, { size: p.outline, z: 'outline' }, { size: p.frame, z: 'frame' }, ...planks, { size: p.frame, z: 'frame' }, { size: p.outline, z: 'outline' }, { size: p.stepOut, z: 'wall', reach: true }, { size: wall - p.stepOut, z: 'wall' }];
      const body = p.doorH - p.frame;
      const rows = [
        { size: p.panelH - p.doorH - p.step - p.outline, z: 'wall' },
        { size: p.outline, z: 'outline' },
        { size: p.frame, z: 'frame' },
        { size: body - p.knobHeight - p.knob / 2, z: 'body' },
        { size: p.knob, z: 'body', knob: true },
        { size: p.knobHeight - p.knob / 2, z: 'body' },
        { size: p.step, z: 'step' },
      ];
      const line = shade(p.door1, -0.45);
      return grid('door', cols, rows, (c, r) => {
        if (r.z === 'wall') return CLEAR;
        if (r.z === 'step') return c.z !== 'wall' || c.reach ? p.stepColor : CLEAR;
        if (c.z === 'wall') return CLEAR;
        if (c.z === 'outline' || r.z === 'outline') return p.outlineColor;
        if (c.z === 'frame' || r.z === 'frame') return p.frameColor;
        if (c.z === 'line') return line;
        if (c.knob && r.knob) return p.knobColor;
        return plankColors[c.k];
      });
    },
  };

  TX.generators = [brick, roof, plaster, timber, window_, door];
  TX.generator = (id) => TX.generators.find((g) => g.id === id);
})();

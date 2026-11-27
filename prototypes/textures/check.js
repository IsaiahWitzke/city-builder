require('./src/core.js');
require('./src/generators.js');
require('./src/presets.js');
const TX = globalThis.TX;

let failed = 0;
function expect(ok, message) {
  if (!ok) {
    failed++;
    console.log('FAIL ' + message);
  }
}

const close = (a, b) => Math.abs(a - b) < 0.001;
const expectedSize = {
  brick: (p) => [p.across * (p.brickW + p.joint), p.courses * (p.brickH + p.joint)],
  roof: (p) => [p.across * p.tileW, p.courses * Math.max(p.tileH, p.shadow + 1 + (p.highlight ? 1.5 : 0) + p.line)],
  plaster: (p) => [p.width, p.height],
  timber: (p) => [p.width, p.height],
  window: (p) => [p.panelW, p.panelH],
  door: (p) => [p.panelW, p.panelH],
};

for (const preset of Object.keys(TX.presets)) {
  for (const g of TX.generators) {
    const p = { ...g.defaults, ...(TX.presets[preset][g.id] || {}) };
    const name = `${preset}/${g.id}`;
    const tex = g.build(p);
    const size = TX.size(tex);
    const [w, h] = expectedSize[g.id](p);
    expect(close(size.width, w) && close(size.height, h), `${name}: size ${size.width} x ${size.height}, expected ${w} x ${h}`);
    expect(tex.cells.length === tex.cols.length * tex.rows.length, `${name}: one cell for each column and row`);
    expect(tex.cells.every((c) => c >= 0 && c < tex.palette.length), `${name}: every cell has a palette index`);
    expect(tex.cols.every((s) => s > 0) && tex.rows.every((s) => s > 0), `${name}: no empty columns or rows`);
    expect(JSON.stringify(g.build(p)) === JSON.stringify(tex), `${name}: the same parameters give the same texture`);
    for (const tpm of [32, 128, 512]) {
      const baked = TX.bake(tex, tpm);
      const ok = baked.xs.every((x, i) => i === 0 || x > baked.xs[i - 1]) && baked.ys.every((y, j) => j === 0 || y > baked.ys[j - 1]);
      expect(ok, `${name}: every logical pixel gets at least 1 pixel at ${tpm} texels per meter`);
    }
  }
}

const brick = TX.generator('brick');
const a = JSON.stringify(brick.build({ ...brick.defaults, seed: 1 }));
const b = JSON.stringify(brick.build({ ...brick.defaults, seed: 2 }));
expect(a !== b, 'a different seed gives different colors');

const tile = TX.grid('tile', [{ size: 10 }, { size: 1 }, { size: 10 }], [{ size: 10 }, { size: 1 }, { size: 10 }], (c, r) => (c.size === 1 || r.size === 1 ? '#000000' : '#ff8800'));
expect(tile.palette.length === 2 && tile.cells[4] === tile.cells[1], 'the 3 x 3 tile from the talk: thin middle row and column are outline');

console.log(failed ? `${failed} checks failed` : 'all checks pass');
process.exit(failed ? 1 : 0);

(function () {
  // The pieces of town.js in the beam look. index.html gives the mesh builders in `c`. All sizes are in meters:
  // a grid unit is settings.townUnit meters. A wall piece stands in its own frame (x along the wall, y up, z
  // out of the wall), with the front of its beams on the wall line.
  //
  // A roof surface lies ROOF above its plane through the wall tops, so the underside of the roof rests on the
  // outer top edge of each wall, as in buildRoof.
  const PARAPET = 0.3;
  const ROOF = 0.12;
  const PARTY = 0.16;
  // A door in a whole wall piece may stand this close to the piece ends (its jamb next to the end post).
  const DOOR_CLEAR = 0.15;
  // A door is at most this part of the wall height, so a lintel and a strip of wall show above it (reference).
  const DOOR_TOP = 0.62;
  // A corner post stands this far out of both wall lines, so its faces do not lie in the plane of the wall beams.
  const PROUD = 0.01;
  // The door jambs and lintel: thinner than the wall posts, as a door frame.
  const JAMB = 0.13;
  // The rafter under each gable edge of the roof (a square log).
  const RAFTER = 0.16;

  globalThis.TOWNVIEW = function (c) {
    const { THREE, settings: S } = c;
    const { WALL, TOWN, HOUSEGEN, GRID } = globalThis;
    const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
    const add = (a, b) => [a[0] + b[0], a[1] + b[1]];
    const mul = (a, k) => [a[0] * k, a[1] * k];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
    const len = (v) => Math.hypot(v[0], v[1]);
    const norm = (v) => mul(v, 1 / len(v));
    const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];

    // The doors of the last build, in meters: the middle of the door on the wall line, and the outward normal.
    let doorSpots = [];
    let insetUnits = 0;

    // A group in the frame of a wall piece: local +z is the outward normal n, and the front of the beams
    // (local z = depth) is on the wall line through `at`. y: the base of the building (on a stone footer).
    function place(g, at, n, depth, y = 0) {
      g.rotation.y = Math.atan2(n[0], n[1]);
      g.position.set(at[0] - n[0] * depth, y, at[1] - n[1] * depth);
      return g;
    }
    // Flat one-sided panels also cast shadows with their front faces, so a lit wall casts its own shadow.
    const bothSides = (m) => {
      m.material.shadowSide = THREE.DoubleSide;
      return m;
    };
    const alongOf = (n) => [n[1], -n[0]];

    // The shared wall pieces of the town: the town builds every house with them, and the industry buildings of
    // index.html (lumber camp, sawmill, furniture shop, windmill) build their walls with them too (kit), so the town
    // is the one source for every wall, door, window, beam, panel, corner post, gable, and rafter.

    // The wall settings of a house from its spec, at full town size: the spec post × townPostScale, the plate, rail,
    // and brace from it, and the door frame (JAMB).
    function wallSettings(spec, height) {
      const p = spec.post * S.townPostScale;
      return { ...c.withSill(WALL.DEFAULT), post: p, plate: 0.85 * p, rail: 0.75 * p, brace: 0.65 * p, railY: spec.railY, height, jamb: JAMB, lintel: JAMB };
    }
    // The look of a house: its style, braces, and beam roughness, and its panels (panel) and gable backing (fill):
    // plaster in a tint (timber), horizontal boards in a paint (board), or vertical boards (barn wood, or a paint).
    function lookOf(spec, paint, plaster) {
      const panel = (poly, z, seed) => bothSides(spec.style === 'timber' ? c.plasterMesh(poly, z, seed, plaster)
        : spec.style === 'board' ? c.clapMesh(WALL.grow(poly, 0.03), z, seed, paint) : c.boardMesh(WALL.grow(poly, 0.03), z, seed, paint));
      const fill = (poly, z, seed) => bothSides(spec.style === 'timber' ? c.plasterMesh(poly, z - 0.015, seed, plaster)
        : spec.style === 'board' ? c.clapMesh(poly, z, seed, paint) : c.boardMesh(poly, z, seed, paint));
      return { style: spec.style, braces: spec.braces, rough: spec.rough, panel, fill };
    }
    // A window sill in a wall piece: the spec sill, lower where the window would not fit under the plate.
    const windowSill = (ws, spec, o) => Math.min(o.sill, Math.max(0.35, ws.height - ws.plate - HOUSEGEN.frame(spec, 'window') - 0.1 - o.height));
    // The layout of a wall piece (no corner posts: they stand apart) with its doors and windows.
    const wallLayout = (ws, look, openings) => WALL.openWall(ws, { corners: false, style: look.style, braces: look.braces, openings });
    // The meshes of a wall piece into g: the beams, the panels, the windows, and a door leaf in each door (with iron
    // straps when the door has hinges, an X brace with cross; none in an open doorway, and no sash in an open window).
    function wallMeshes(g, layout, ws, look, seed, cross = false) {
      layout.beams.forEach((bm, k) => g.add(c.wallBeam(bm, seed + k, look.rough)));
      layout.panels.forEach((poly, k) => g.add(look.panel(poly, ws.inset, seed + 20 + k)));
      layout.openings.forEach((o, k) => {
        if (o.kind === 'window') {
          if (!o.open) g.add(c.windowUnit(o, ws, seed + 60 + k));
          return;
        }
        if (o.open) return;
        const h = o.y1 - o.y0;
        const leaf = c.doorLeaf(o.x1 - o.x0 - 0.01, h - 0.01, { hinge: (o.x0 + o.x1) / 2 >= 0 ? 1 : -1, seed: seed + 70 + k, handleY: 0.05 * h, hinges: o.hinges, cross });
        leaf.position.set((o.x0 + o.x1) / 2, (o.y0 + o.y1) / 2, ws.inset + 0.02);
        g.add(leaf);
      });
    }
    // The gable triangle above a wall piece under one peak (W: the house width under the roof, pitch in radians): for
    // timber a king post and 2 braces in a V with plaster panels and a backing (WALL.gable), else one board backing.
    function gable(g, ws, look, W, pitch, seed) {
      if (look.style !== 'timber') {
        const H = ws.height;
        g.add(look.fill([[-W / 2, H], [W / 2, H], [0, H + (W / 2) * Math.tan(pitch)]], ws.inset, seed + 40));
        return;
      }
      const gb = WALL.gable(ws, W, pitch, ws.post);
      gb.beams.forEach((bm, k) => g.add(c.wallBeam(bm, seed + 80 + k, look.rough)));
      gb.panels.forEach((poly, k) => g.add(look.panel(poly, ws.inset, seed + 90 + k)));
      gb.backing.forEach((poly, k) => g.add(look.fill(poly, ws.inset, seed + 95 + k)));
    }
    // A rafter (a square log, RAFTER) from A to Bq in the wall plane, with its top on the line A-Bq (the underside of
    // the roof); ext: how far it runs past A and Bq.
    function rafterBeam(A, Bq, ext, seed, rough) {
      const u = norm(sub(Bq, A));
      const below = u[0] > 0 ? [u[1], -u[0]] : [-u[1], u[0]];
      const down = mul(below, RAFTER / 2);
      return c.wallBeam({ a: add(A, down), b: add(Bq, down), width: RAFTER, depth: RAFTER, extend: ext }, seed, rough);
    }
    // The 2 rafters under the edges of a gable roof above a wall piece (W wide under the roof, eave and gable overhang
    // of the roof), as on a town house: from the eaves, where they run out under the eave overhang, to the ridge, where
    // they meet; their outer faces 2 cm past the gable overhang.
    function gableRafters(ws, W, pitch, eave, gableOverhang, seed, rough) {
      const g = new THREE.Group();
      g.position.z = ws.depth + gableOverhang + 0.02 - RAFTER;
      const ridge = [0, ws.height + (W / 2) * Math.tan(pitch)];
      [-1, 1].forEach((side, k) => {
        const A = [(side * W) / 2, ws.height];
        const u = norm(sub(ridge, A));
        g.add(rafterBeam(A, ridge, [eave / Math.abs(u[0]), RAFTER / 2], seed + 120 + k, rough));
      });
      return g;
    }
    // The size of a corner post (it stands PROUD out of both wall lines), and a post of that size, top high.
    const postSize = (s) => Math.max(s.post, s.depth) + 2 * PROUD;
    const postBeam = (size, top, seed, rough) => c.wallBeam({ a: [0, 0], b: [0, top], width: size, depth: size, extend: 0 }, seed, rough);
    // The scale of the town's inset (each house is built at full size and scaled by it).
    const insetScale = () => 1 - (2 * Math.min(Math.max(S.townInset, 0), 0.2 * S.townUnit)) / S.townUnit;
    // The wall kit of one industry building, as a town house: a house spec from the seed in a given style (timber always
    // gets braces), its wall settings at full town size and the town wall height, its look (the panels in a paint), its
    // door as the town sizes doors (hinges on vertical boards, as the house generator), and the scale k of the inset: the
    // caller builds the building at full size and scales it by k, as the town does.
    function kit(seed, style, paint = null) {
      const base = HOUSEGEN.generate(seed);
      const spec = { ...base, style, braces: style === 'timber' && base.braces === 'none' ? 'up' : base.braces };
      const look = lookOf(spec, paint, style === 'timber' ? c.plasterPaint(spec.plaster) : null);
      const d = spec.openings.find((o) => o.kind === 'door');
      const door = { width: d.width * S.townDoorScale, height: Math.min(d.height * S.townDoorScale, DOOR_TOP * S.townWallHeight), hinges: style === 'vertical' };
      return { spec, s: wallSettings(spec, S.townWallHeight), look, door, k: insetScale() };
    }

    // A barn (kind TOWN.BARN), as on the barn icon: vertical boards in the owner family's color with no braces, rough
    // beams, a steep slate roof (barnPitch) with a wood ridge beam, taller walls (townBarnHeight), no footer, a closed
    // loft door in each gable under one peak, one big square X-braced door under a loft door, and no windows.
    function building(b) {
      const barn = TOWN.kindOf(b.key) === TOWN.BARN;
      let spec = HOUSEGEN.generate(Math.floor(TOWN.hash(S.townSeed, b.first, 5) * 1e6));
      if (barn) spec = { ...spec, style: 'vertical', braces: 'none', rough: S.barnRough, roof: { ...spec.roof, covering: 'slate', pitch: S.barnPitch } };
      const s = wallSettings(spec, barn ? S.townBarnHeight : S.townWallHeight);
      const base = !barn && TOWN.hash(S.townSeed, b.first, 13) < S.townFootChance ? S.footHeight : 0;
      const pitch = barn ? S.barnPitch : Math.max(spec.roof.pitch, S.townPitchMin);
      const run = 0.5 * S.townUnit * (1 - 2 * insetUnits);
      const rise = Math.tan((pitch * Math.PI) / 180) * run;
      const family = TOWN.family(b.key) % c.FAMILY_KEYS.length;
      const paint = spec.style === 'board' || barn ? c.paintUniforms(S[c.FAMILY_KEYS[family]]) : null;
      const plaster = spec.style === 'timber' ? c.plasterPaint(spec.plaster) : null;
      const look = lookOf(spec, paint, plaster);
      const { panel, fill } = look;
      // roofLocal: the roof height above the base of the building; roofY: above the ground.
      const roofLocal = (level) => s.height + ROOF + level * rise;
      const roofY = (level) => base + roofLocal(level);
      return { ...b, barn, spec, s, look, base, pitch, run, rise, roofLocal, roofY, panel, fill, seed: Math.floor(TOWN.hash(b.first, 11) * 1e4) };
    }

    // A wall piece for one face: one straight openWall from the cell center on one side of the
    // grid edge to the cell center on the other side, with its doors and windows laid out in it,
    // and above the plate a gable panel up to the roof at both ends and at the edge middle. At a corner post the
    // piece stops at the inner face of the post (trims t0, t1), and the gable panel still runs out to the corner.
    // Under each gable edge of the roof a rafter runs from the eave to the ridge. On a stone footer, the door
    // and its jambs go down to the ground, and a footer slab runs under the piece (feet: the joint at each end:
    // 'own' corner slab, 'other' (stops at the other slab), or 'joint').
    function faceWall(f, B, list, i, t0, t1, feet) {
      const U = S.townUnit;
      const [h0, h1] = f.halves;
      const C0 = mul(h0.b, U);
      const C1 = mul(h1.b, U);
      const d = sub(C1, C0);
      const dir = norm(d);
      const at = mid(add(C0, mul(dir, t0)), sub(C1, mul(dir, t1)));
      let n = norm([-d[1], d[0]]);
      if (dot(n, f.n) < 0) n = mul(n, -1);
      const along = alongOf(n);
      const ws = { ...B.s, width: len(d) - t0 - t1 };
      const frame = (kind) => (kind === 'door' ? JAMB : HOUSEGEN.frame(B.spec, kind));
      const clear = list.some((o) => o.kind === 'door') ? DOOR_CLEAR : B.s.post / 2 + HOUSEGEN.MARGIN;
      const xs = TOWN.placeOpenings(list, ws.width, { clear, gap: HOUSEGEN.GAP, frame });
      const openings = list.map((o, k) => ({ kind: o.kind, x: xs[k], width: o.width, height: o.height, hinges: o.hinges, sill: o.kind === 'window' ? windowSill(ws, B.spec, o) : o.sill }));
      const layout = wallLayout(ws, B.look, openings);
      for (const o of layout.openings) if (o.kind === 'door') doorSpots.push({ at: add(at, mul(along, (o.x0 + o.x1) / 2)), n, width: o.x1 - o.x0 });
      const doorGaps = [];
      for (const o of layout.openings.filter((x) => x.kind === 'door')) {
        doorGaps.push([o.x0 - JAMB, o.x1 + JAMB]);
        if (!B.base) continue;
        for (const bm of layout.beams) {
          const x = bm.a[0];
          if (bm.b[0] !== x || !(Math.abs(x - (o.x0 - bm.width / 2)) < 1e-6 || Math.abs(x - (o.x1 + bm.width / 2)) < 1e-6)) continue;
          if (bm.a[1] < bm.b[1]) bm.a = [x, -B.base];
          else bm.b = [x, -B.base];
        }
        o.y0 = -B.base;
      }
      const g = new THREE.Group();
      const seed = B.seed * 31 + i * 7;
      wallMeshes(g, layout, ws, B.look, seed, B.barn);
      const H = ws.height;
      const top = (w, end) => (w.terrace ? H + PARAPET : B.roofLocal(w.levels[end]) - 0.03);
      const xs3 = [dot(sub(C0, at), along), dot(sub(mul(f.at, U), at), along), dot(sub(C1, at), along)];
      const pts = [[xs3[0], top(h0, 1)], [xs3[1], top(h0, 0)], [xs3[2], top(h1, 1)]]
        .sort((a, b) => a[0] - b[0]).map(([x, y]) => [x, Math.max(H, y)]);
      const [a, m, b] = pts;
      const peaked = !h0.terrace && h0.levels[1] === 0 && h1.levels[1] === 0 && h0.levels[0] > 0 && Math.abs(m[0] - (a[0] + b[0]) / 2) < 0.02 && Math.abs(t0 - t1) < 1e-6;
      if (peaked && B.barn) {
        // A barn gable under one peak, as on the barn icon: a closed loft door in a frame, as tall as fits under the
        // roof above its frame posts (WALL.barnGable), or only a king post where no door fits.
        const W = len(d);
        const pitch = Math.atan2(B.rise, B.run);
        const [lx, sill] = [0.22, 0.12];
        const room = (W / 2 - lx - ws.jamb) * Math.tan(pitch) - 0.08 - sill - ws.lintel;
        const gable = WALL.barnGable(ws, W, pitch, ws.post, room >= 0.25 ? { width: 2 * lx, height: Math.min(0.55, room), sill } : null);
        gable.beams.forEach((bm, k) => g.add(c.wallBeam(bm, seed + 80 + k, B.spec.rough)));
        gable.panels.forEach((poly, k) => g.add(B.panel(poly, ws.inset, seed + 90 + k)));
        gable.backing.forEach((poly, k) => g.add(B.fill(poly, ws.inset - 0.015, seed + 95 + k)));
        if (gable.opening) g.add(c.loftDoor(gable.opening, ws, seed + 99));
      } else if (peaked && B.spec.style === 'timber') {
        // A gable under one peak, as on the house: a king post and 2 braces in a V (WALL.gable).
        gable(g, ws, B.look, len(d), Math.atan2(B.rise, B.run), seed);
      } else if (Math.max(...pts.map((p) => p[1])) > H + 0.02) {
        const line = a[1] + ((b[1] - a[1]) * (m[0] - a[0])) / (b[0] - a[0]);
        const clean = (poly) => poly.filter((q, k) => Math.hypot(q[0] - poly[(k + 1) % poly.length][0], q[1] - poly[(k + 1) % poly.length][1]) > 1e-6);
        const polys = m[1] >= line - 1e-6
          ? [[[a[0], H], [b[0], H], b, m, a]]
          : [[[a[0], H], [m[0], H], m, a], [[m[0], H], [b[0], H], b, m]];
        polys.map(clean).filter((p) => p.length >= 3).forEach((p, k) => g.add(B.fill(p, ws.inset, seed + 40 + k)));
      }
      if (!h0.terrace) {
        // Rafters under the sloped parts of the roof edge above this piece: the top of each rafter is on the
        // underside of the roof, its outer face 2 cm past the gable overhang. The low end runs out under the eave
        // overhang; the high end meets the rafter from the other side at the ridge.
        const under = [[xs3[0], h0.levels[1]], [xs3[1], h0.levels[0]], [xs3[2], h1.levels[1]]].sort((p, q) => p[0] - q[0]);
        const rafters = new THREE.Group();
        rafters.position.z = ws.depth + S.townGableOverhang + 0.02 - RAFTER;
        for (let k = 0; k < 2; k++) {
          const [p, q] = [under[k], under[k + 1]];
          if (p[1] === q[1]) continue;
          const [lo, hi] = p[1] < q[1] ? [p, q] : [q, p];
          const A = [lo[0], H + lo[1] * B.rise];
          const Bq = [hi[0], H + hi[1] * B.rise];
          const u = norm(sub(Bq, A));
          const lowExt = lo[1] === 0 ? S.townOverhang / Math.abs(u[0]) : WALL.JOIN;
          const highExt = hi[1] === Math.max(...under.map((x) => x[1])) ? RAFTER / 2 : WALL.JOIN;
          rafters.add(rafterBeam(A, Bq, [lowExt, highExt], seed + 120 + k, B.spec.rough));
        }
        g.add(rafters);
      }
      if (B.base) {
        // The stone footer under this piece, from the ground to the base, out footOut from the wall line.
        const out = S.footOut;
        const t = ws.depth + out;
        const center = (xs3[0] + xs3[2]) / 2;
        const end = (x, code) => x + Math.sign(x - center) * (code === 'own' ? out : code === 'other' ? -ws.depth : 0);
        const ends = [[end(xs3[0], feet[0]), feet[0] === 'own' ? 0 : 1], [end(xs3[2], feet[1]), feet[1] === 'own' ? 0 : 1]].sort((p, q) => p[0] - q[0]);
        const pieces = [];
        let [from, flag] = ends[0];
        for (const [a0, b0] of doorGaps.sort((p, q) => p[0] - q[0])) {
          if (a0 - from > 0.05) pieces.push([from, a0, flag, 0]);
          [from, flag] = [Math.max(from, b0), 0];
        }
        if (ends[1][0] - from > 0.05) pieces.push([from, ends[1][0], flag, ends[1][1]]);
        pieces.forEach(([a0, b0, fa, fb], k) => {
          const slab = c.blockMesh({ width: t, height: B.base, length: b0 - a0, bevel: 0.02, segments: 2, lengthSegments: 1 }, [fa, fb], B.seed + i * 5 + k);
          slab.rotation.y = Math.PI / 2;
          slab.position.set((a0 + b0) / 2, -B.base / 2, ws.depth + out - t / 2);
          g.add(slab);
        });
      }
      return place(g, at, n, ws.depth, B.base);
    }

    const cornerSize = (B) => postSize(B.s);
    // An inside corner: both outward normals point between the 2 wall halves.
    const concave = (j) => dot(add(j.halves[0].wall.n, j.halves[1].wall.n), add(j.halves[0].dir, j.halves[1].dir)) > 0;

    // A post where wall halves meet: always at corners, at straight joints by `townPosts` (every joint, only at
    // cell centers, or none) or when the wall bends more than `postBend`.
    // A post goes up into the underside of the roof above it.
    function jointPost(j, B, i) {
      if (j.kind === 'end' || !j.center) return null;
      if (j.kind === 'straight') {
        const rhythm = S.townPosts;
        if (!(j.bend > S.postBend || rhythm === 'every' || (rhythm === 'alternate' && j.center))) return null;
      }
      const s = B.s;
      const at = mul(j.at, S.townUnit);
      const levels = j.halves.map((h) => (h.wall.terrace ? 0 : h.wall.levels[j.center ? 1 : 0]));
      const top = s.height + Math.max(...levels) * B.rise + 0.03;
      const seed = B.seed * 37 + i * 3;
      const g = new THREE.Group();
      const [n1, n2] = j.halves.map((h) => h.wall.n);
      if (j.kind === 'corner') {
        const size = cornerSize(B);
        const out = add(n1, n2);
        const k = 1 / Math.max(0.5, 1 + dot(n1, n2));
        const center = concave(j) ? at : sub(at, mul(out, (size / 2 - PROUD) * k));
        g.add(postBeam(size, top, seed, B.spec.rough));
        return place(g, add(center, mul(n1, size / 2)), n1, size, B.base);
      }
      const n = norm(add(n1, n2));
      g.add(c.wallBeam({ a: [0, 0], b: [0, top], width: s.post, depth: s.depth + 0.01, extend: 0 }, seed, B.spec.rough));
      return place(g, at, n, s.depth, B.base);
    }

    // A party-wall half on the line from M to C: plaster on both sides, a cap along the top, and a post at C.
    // Its top follows the higher roof next to it, plus partyRise.
    function partyWall(p, Bs, i) {
      const U = S.townUnit;
      const M = mul(p.a, U);
      const C = mul(p.b, U);
      const at = mid(M, C);
      const d = sub(C, M);
      const n = norm([-d[1], d[0]]);
      const xC = dot(sub(C, at), alongOf(n));
      const top = (end) => Math.max(...p.owners.map((o, k) => (p.terrace[k] ? Bs[o].base + Bs[o].s.height + PARAPET : Bs[o].roofY(p.levels[k][end])))) + S.partyRise;
      const ends = [[-xC, top(0)], [xC, top(1)]].sort((a, b) => a[0] - b[0]);
      const [[x0, y0], [x1, y1]] = ends;
      const g = new THREE.Group();
      g.add(bothSides(c.plasterMesh([[x0, 0], [x1, 0], [x1, y1], [x0, y0]], PARTY / 2, 500 + i)));
      const back = new THREE.Group();
      back.rotation.y = Math.PI;
      back.add(bothSides(c.plasterMesh([[-x1, 0], [-x0, 0], [-x0, y0], [-x1, y1]], PARTY / 2, 700 + i)));
      g.add(back);
      const cap = new THREE.Group();
      cap.position.z = -(PARTY + 0.05) / 2;
      cap.add(c.wallBeam({ a: [x0, y0], b: [x1, y1], width: 0.07, depth: PARTY + 0.05, extend: 0.04 }, 900 + i));
      const eave = Math.max(...p.owners.map((o) => Bs[o].base + Bs[o].s.height));
      cap.add(c.wallBeam({ a: [xC, 0], b: [xC, Math.min(top(1), eave)], width: 0.14, depth: PARTY + 0.05, extend: 0 }, 950 + i));
      g.add(cap);
      return place(g, at, n, 0);
    }

    const plane = (a, b, d) => {
      const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
      const v = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
      const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      return (x, z) => a[1] - (n[0] * (x - a[0]) + n[2] * (z - a[2])) / n[1];
    };
    // A point of a roof quarter, from its standard coordinates (x and z from -0.5 at the grid point to 0 at the cell
    // center, past 0 on an overhang) onto its 4 points: grid point, u edge middle, cell center, v edge middle.
    const onQuarter = (P, x, z) => {
      const [s, t] = [2 * x + 1, 2 * z + 1];
      const w = [(1 - s) * (1 - t), s * (1 - t), s * t, (1 - s) * t];
      return [0, 1].map((i) => w.reduce((sum, wk, k) => sum + wk * P[k][i], 0));
    };

    const sub3 = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    const unit3 = (v) => {
      const l = Math.hypot(...v);
      return l > 1e-9 ? v.map((x) => x / l) : null;
    };
    // The tile frame of a roof plane: N out of the roof, U level along it, V down the slope.
    function frameOf(a, b, d) {
      let n = unit3(cross(sub3(b, a), sub3(d, a)));
      if (n[1] < 0) n = n.map((x) => -x);
      const u = unit3(cross(n, [0, 1, 0])) ?? [0, 0, 1];
      return { n, u, v: cross(n, u) };
    }

    // All roof quarters of a building in one mesh. Each quarter is 2 triangles that fold on the diagonal from
    // its corner to the cell center, in the standard quarter (x and z from -0.5 to 0), mapped onto the 4 points of
    // the quarter (onQuarter), so it follows an inset or turned outline. On open sides the roof runs on past the wall.
    // Each vertex carries the tile frame of its plane (roofFrameMaterial): x is the slope distance down from the
    // ridge height, so tile rows run level across quarters, hips, and valleys; z is the distance along the plane.
    // An open side is an eave where the roof is level along it (townOverhang), else a gable (townGableOverhang).
    function roof(B, quarters) {
      const U = S.townUnit;
      const overhang = (h, k) => (h === k ? S.townOverhang : S.townGableOverhang);
      const ridgeY = B.model === 'terrace' ? B.base + B.s.height : B.roofY(B.model === 'strip' ? 2 : 1);
      const sin = Math.sin((B.pitch * Math.PI) / 180);
      const out = { position: [], roofP: [], roofU: [], roofV: [], roofN: [], roofTop: [] };
      let length = 0;
      // One triangle; `up` is the top-face point of each vertex (for its slope distance), and `facing` the
      // direction the face must point to.
      const tri = (ps, ups, frame, top, facing) => {
        const n = cross(sub3(ps[1], ps[0]), sub3(ps[2], ps[0]));
        const order = dot3(n, facing) < 0 ? [0, 2, 1] : [0, 1, 2];
        for (const i of order) {
          const v = (ridgeY - ups[i][1]) / sin;
          if (top) length = Math.max(length, v);
          out.position.push(...ps[i]);
          out.roofP.push(v, 0, dot3(ups[i], frame.u));
          out.roofU.push(...frame.u);
          out.roofV.push(...frame.v);
          out.roofN.push(...frame.n);
          out.roofTop.push(top ? 1 : 0);
        }
      };
      for (const q of quarters) {
        const [h0, h1, h2, h3] = q.heights;
        const P = q.points;
        const toU = (m) => (m / U) * (0.5 / len(sub(mid(P[1], P[2]), mid(P[0], P[3]))));
        const toV = (m) => (m / U) * (0.5 / len(sub(mid(P[3], P[2]), mid(P[0], P[1]))));
        const eu = q.open[0] ? toU(overhang(h1, h2)) : 0;
        const ev = q.open[1] ? toV(overhang(h2, h3)) : 0;
        const corner = [-0.5, h0, -0.5];
        const first = plane(corner, [0, h1, -0.5], [0, h2, 0]);
        const second = plane(corner, [0, h2, 0], [-0.5, h3, 0]);
        // On open sides the top face stops `bevel` short of the roof edge, and a chamfer runs from there down
        // to `bevel` below the top at the edge, then the edge face goes down to the underside.
        const bevel = Math.min(S.townRoofBevel, 0.6 * ROOF);
        const iu = eu > 0 ? eu - toU(bevel) : eu;
        const iv = ev > 0 ? ev - toV(bevel) : ev;
        const corners = (u, v) => [corner, [u, first(u, -0.5), -0.5], [u, (first(u, v) + second(u, v)) / 2, v], [-0.5, second(-0.5, v), v]];
        const y = (l) => (q.model === 'terrace' ? B.base + B.s.height + 0.02 : B.roofY(l));
        const point = ([x, l, z]) => {
          const [wx, wz] = onQuarter(P, x, z);
          return [wx * U, y(l), wz * U];
        };
        const outer = corners(eu, ev).map(point);
        const top = corners(iu, iv).map(point);
        const rim = outer.map(([x, yy, z]) => [x, yy - bevel, z]);
        const low = outer.map(([x, yy, z]) => [x, yy - ROOF, z]);
        const center = outer.reduce((s, p) => s.map((x, i) => x + p[i] / 4), [0, 0, 0]);
        const up = [0, 1, 0];
        const down = [0, -1, 0];
        for (const [a, b, d] of [[0, 1, 2], [0, 2, 3]]) {
          const frame = frameOf(top[a], top[b], top[d]);
          tri([top[a], top[b], top[d]], [top[a], top[b], top[d]], frame, true, up);
          tri([low[a], low[b], low[d]], [outer[a], outer[b], outer[d]], frame, false, down);
        }
        const frame = frameOf(top[0], top[1], top[2]);
        for (const [i, j, open] of [[1, 2, eu > 0], [2, 3, ev > 0]]) {
          if (!open) continue;
          const facing = sub3([(outer[i][0] + outer[j][0]) / 2, center[1], (outer[i][2] + outer[j][2]) / 2], center);
          tri([top[i], rim[i], rim[j]], [top[i], outer[i], outer[j]], frame, false, facing);
          tri([top[i], rim[j], top[j]], [top[i], outer[j], top[j]], frame, false, facing);
          tri([rim[i], low[i], low[j]], [outer[i], outer[i], outer[j]], frame, false, facing);
          tri([rim[i], low[j], rim[j]], [outer[i], outer[j], outer[j]], frame, false, facing);
        }
      }
      const geometry = new THREE.BufferGeometry();
      for (const [name, values] of Object.entries(out)) geometry.setAttribute(name, new THREE.Float32BufferAttribute(values, name === 'roofTop' ? 1 : 3));
      geometry.computeVertexNormals();
      const material = B.model === 'terrace'
        ? new THREE.MeshStandardMaterial({ color: '#c9a58f', roughness: 0.9, wireframe: S.wireframe })
        : c.roofFrameMaterial(B.spec.roof.covering, length, B.seed);
      const mesh = new THREE.Mesh(geometry, material);
      mesh.castShadow = mesh.receiveShadow = true;
      return mesh;
    }

    // At a gable end the beam runs out over the roof overhang and 4 cm past it; elsewhere 5 cm past the segment.
    // Its top stands 7 cm above the ridge line, so it sits down on the 2 slopes.
    function ridgeBeam(r, B, i) {
      const U = S.townUnit;
      const a = mul(r.a, U);
      const b = mul(r.b, U);
      const d = sub(b, a);
      const [ea, eb] = r.open.map((open) => (open ? S.townGableOverhang + 0.04 : 0.05));
      const { mesh } = c.beamMesh(S.normals, { width: 0.2, height: 0.24, length: len(d) + ea + eb, bevel: 0.03, segments: 1, lengthSegments: 1 }, false, B.seed + i);
      const g = new THREE.Group();
      g.add(mesh);
      g.rotation.y = Math.atan2(d[0], d[1]);
      const m = add(mid(a, b), mul(norm(d), (eb - ea) / 2));
      g.position.set(m[0], B.roofY(r.level) - 0.17, m[1]);
      return g;
    }

    // The grid lines around the points (the dual grid): from the center of each cell to the center of the cell across
    // each of its edges, and to the edge middle at the border. So each grid point (a building, a field, a tree) is inside
    // its own square, and the lines are where the walls run. On the square grid this is the grid moved by half a unit.
    function gridLines(grid) {
      const U = S.townUnit;
      const center = (c) => grid.cells[c].reduce((s, p) => [s[0] + grid.points[p][0] / grid.cells[c].length, s[1] + grid.points[p][1] / grid.cells[c].length], [0, 0]);
      const pos = [];
      const seg = (a, b) => pos.push(a[0] * U, 0.01, a[1] * U, b[0] * U, 0.01, b[1] * U);
      grid.cells.forEach((cell, c) => {
        cell.forEach((a, k) => {
          const b = cell[(k + 1) % cell.length];
          const o = GRID.across(grid, c, a, b);
          if (o === null) seg(center(c), mid(grid.points[a], grid.points[b]));
          else if (o > c) seg(center(c), center(o));
        });
      });
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
      return new THREE.LineSegments(geometry, new THREE.LineBasicMaterial({ color: '#97a3ae' }));
    }

    function buildAt(board, unit) {
      doorSpots = [];
      const town = TOWN.inset(TOWN.build(board), { inset: insetUnits, turn: (S.townTurn * Math.PI) / 180, seed: S.townSeed, margin: Math.max(S.townOverhang, S.townGableOverhang) / S.townUnit });
      const Bs = town.plan.buildings.map(building);
      const doors = Bs.map((B) => {
        if (B.barn) return { width: 1.4, height: Math.min(1.4, S.townBarnHeight - 0.55), hinges: true };
        const d = B.spec.openings.find((x) => x.kind === 'door');
        return { width: d.width * S.townDoorScale, height: Math.min(d.height * S.townDoorScale, DOOR_TOP * S.townWallHeight), hinges: d.hinges };
      });
      const windowChance = (b) => (Bs[b.id].barn ? 0 : S.windowChance);
      const onPath = (p) => TOWN.isPath(board.key(p));
      // A barn door goes on a gable face under one peak (where faceWall puts the loft door), so it stands under the loft.
      const underPeak = ({ halves: [h0, h1] }) => !h0.terrace && h0.levels[1] === 0 && h1.levels[1] === 0 && h0.levels[0] > 0;
      const prefer = (f) => (Bs[f.owner].barn ? underPeak(f) : onPath(f.q) || town.grid.neighbors[f.q].some(onPath));
      const busy = new Set(TOWN.industries(board).flatMap((s) => [s.p, ...[...s.props, s.front].filter((q) => board.key(q) === null)]));
      const avoid = (f) => busy.has(f.q);
      const props = TOWN.props(town, { unit: S.townUnit, seed: S.townSeed, windowChance, doors, maxWindows: 2, clear: 0.38, doorClear: DOOR_CLEAR, gap: HOUSEGEN.GAP, frame: JAMB, trim: 0.12, prefer, avoid });
      const group = new THREE.Group();
      // At a convex corner, each wall half stops at the inner face of the corner post.
      const trims = new Map();
      const trimOf = (w) => trims.get(w) ?? { a: 0, b: 0 };
      // The footer joint at the cell-center end of each wall half: at a convex corner the first half owns the
      // corner slab and the second stops at it.
      const feet = new Map();
      for (const j of town.joints) {
        if (j.center) j.halves.forEach((h, k) => feet.set(h.wall, j.kind === 'corner' && !concave(j) ? (k === 0 ? 'own' : 'other') : 'joint'));
        if (j.kind !== 'corner' || concave(j)) continue;
        for (const h of j.halves) trims.set(h.wall, { ...trimOf(h.wall), [j.center ? 'b' : 'a']: cornerSize(Bs[j.owner]) - PROUD });
      }
      town.faces.forEach((f, i) => group.add(faceWall(f, Bs[f.owner], props.filter((p) => p.face === f), i, trimOf(f.halves[0]).b, trimOf(f.halves[1]).b,
        f.halves.map((h) => feet.get(h) ?? 'joint'))));
      town.joints.forEach((j, i) => {
        const post = jointPost(j, Bs[j.owner], i);
        if (post) group.add(post);
      });
      town.parties.forEach((p, i) => group.add(partyWall(p, Bs, i)));
      Bs.forEach((B) => group.add(roof(B, town.quarters.filter((q) => q.owner === B.id))));
      town.ridges.forEach((r, i) => (Bs[r.owner].spec.roof.covering === 'planks' || Bs[r.owner].barn) && group.add(ridgeBeam(r, Bs[r.owner], i)));
      // For each barn, a face with no door toward an empty point, for a stack of hay bales.
      const doorFaces = new Set(props.filter((p) => p.kind === 'door').map((p) => p.face));
      const baleSpots = Bs.filter((B) => B.barn).flatMap((B) => {
        const free = town.faces.filter((f) => f.owner === B.id && !doorFaces.has(f) && board.key(f.q) === null && !busy.has(f.q));
        if (!free.length) return [];
        const f = free[Math.floor(TOWN.hash(S.townSeed, B.first, 21) * free.length)];
        return [{ at: mul(f.at, S.townUnit), n: f.n, seed: B.first }];
      });
      // For crates and barrels: each face as a wall line from cell center to cell center in meters, with its outward
      // normal, open: an empty point (not a path, field, or tree) in front of it, and base: the stone footer height.
      const faceLines = town.faces.map((f) => {
        const [a, b] = f.halves.map((h) => mul(h.b, S.townUnit));
        const d = sub(b, a);
        let n = norm([-d[1], d[0]]);
        if (dot(n, f.n) < 0) n = mul(n, -1);
        return { a, b, n, open: board.key(f.q) === null, base: Bs[f.owner].base };
      });
      const lines = gridLines(town.grid);
      lines.visible = S.townGridLines;
      group.add(lines);
      const count = (m) => Bs.filter((B) => B.model === m).length;
      const info = `town: ${Bs.length} buildings (${count('rows')} rows, ${count('strip')} strips${count('terrace') ? `, ${count('terrace')} terraces` : ''}) · `
        + `${town.walls.length} wall halves, ${town.parties.length} party-wall halves, ${town.quarters.length} roof quarters · `
        + `${props.filter((p) => p.kind === 'door').length} doors, ${props.filter((p) => p.kind === 'window').length} windows · 1 grid unit = ${unit} m, buildings inset ${S.townInset} m (× ${(1 - 2 * insetUnits).toFixed(2)}) · click: fill a point, right click: empty it`;
      return { group, info, lines, town, doors: doorSpots, baleSpots, faceLines };
    }

    // The town with each building inset townInset from its grid lines and scaled by s = 1 - 2 × inset / unit (heights,
    // beams, doors, and roof too): built at the unit U / s, then scaled by s about the origin, so the grid points stay in
    // place. The positions that leave the build (doors, bale spots, face lines) are scaled the same way.
    function build(board) {
      const U = S.townUnit;
      insetUnits = Math.min(Math.max(S.townInset, 0), 0.2 * U) / U;
      const s = 1 - 2 * insetUnits;
      S.townUnit = U / s;
      let out;
      try {
        out = buildAt(board, U);
      } finally {
        S.townUnit = U;
      }
      out.group.scale.setScalar(s);
      const at = (p) => mul(p, s);
      return {
        ...out,
        doors: out.doors.map((d) => ({ ...d, at: at(d.at), width: d.width * s })),
        baleSpots: out.baleSpots.map((b) => ({ ...b, at: at(b.at) })),
        faceLines: out.faceLines.map((f) => ({ ...f, a: at(f.a), b: at(f.b), base: f.base * s })),
      };
    }

    return { build, kit, wallLayout, wallMeshes, windowSill, gable, gableRafters, postSize, postBeam, PROUD };
  };
})();

(function () {
  // A timber-framed wall in the x (across) / y (up) plane, facing +z. Beams stand from z = 0 to their
  // depth; the plaster panels sit at z = inset, behind the front of the beams.
  const DEFAULT = { width: 2.4, height: 2.4, sill: 0.26, plate: 0.22, post: 0.26, rail: 0.2, railY: 1.0, brace: 0.17, depth: 0.2, inset: 0.1 };

  const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
  const rect = (x0, x1, y0, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];

  // The part of a convex polygon where f(p) >= 0, for a linear f.
  function clip(poly, f) {
    const out = [];
    for (let i = 0; i < poly.length; i++) {
      const a = poly[i];
      const b = poly[(i + 1) % poly.length];
      const fa = f(a);
      const fb = f(b);
      if (fa >= 0) out.push(a);
      if ((fa >= 0) !== (fb >= 0)) {
        const t = fa / (fa - fb);
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
      }
    }
    return out;
  }

  function area(poly) {
    let s = 0;
    for (let i = 0; i < poly.length; i++) {
      const a = poly[i];
      const b = poly[(i + 1) % poly.length];
      s += a[0] * b[1] - b[0] * a[1];
    }
    return s / 2;
  }

  // extend: how far the beam goes past a and b, one number for both ends or [at a, at b]. A beam end that
  // stops at another beam goes JOIN into it, so the bevels at its end leave no hole to see through.
  const beam = (a, b, width, depth, extend = 0) => ({ a, b, width, depth, extend });
  const JOIN = 0.04;
  const DOOR_MIN_BAY = 0.25;
  // The sill beam along the bottom of a wall, or none when s.sill is 0: the posts and panels then start at
  // the ground, and the posts go JOIN into it.
  const sillBeam = (s, hw, ends) => (s.sill > 0 ? [beam([-hw, s.sill / 2], [hw, s.sill / 2], s.sill, s.depth, ends)] : []);

  // A convex, counterclockwise polygon moved out by d on every edge.
  function grow(poly, d) {
    const normal = (a, b) => {
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      return [(b[1] - a[1]) / l, -(b[0] - a[0]) / l];
    };
    return poly.map((p, i) => {
      const n0 = normal(poly[(i + poly.length - 1) % poly.length], p);
      const n1 = normal(p, poly[(i + 1) % poly.length]);
      const k = d / (1 + dot(n0, n1));
      return [p[0] + (n0[0] + n1[0]) * k, p[1] + (n0[1] + n1[1]) * k];
    });
  }

  // The two parts of a convex polygon on each side of a brace from a to b with this width.
  function splitByBrace(poly, a, b, width) {
    const d = sub(b, a);
    const len = Math.hypot(d[0], d[1]);
    const n = [-d[1] / len, d[0] / len];
    const side = (p) => dot(sub(p, a), n);
    return [clip(poly, (p) => side(p) - width / 2), clip(poly, (p) => -side(p) - width / 2)];
  }

  const distinct = (poly) => poly.filter((p, i) => Math.hypot(...sub(p, poly[(i + 1) % poly.length])) > 1e-7);
  const usable = (polys) => polys.map(distinct).filter((p) => p.length >= 3 && area(p) > 1e-6);

  // `corners: false` leaves out the corner posts, for a wall that fits between two walls with corner posts.
  // With a door ({ width, height, offset }), jamb posts frame an opening centered at x = offset, from the sill
  // up to height, with a lintel and a panel above it (or up to the plate, which is then the lintel). The middle
  // post is left out. Each bay beside the door gets a rail at the height of the lintel, so lintel and rails make
  // one line across the wall, and a brace up to it when the bay is at least 0.7 m wide. A bay narrower than
  // DOOR_MIN_BAY is not made: the door moves to the wall end, and the next wall is its jamb.
  // `simple: true` keeps only the sill, plate, corner posts, and door frame: no middle post, rails, or braces,
  // so each bay is one full-height panel.
  function layout(s = DEFAULT, { corners = true, door = null, simple = false } = {}) {
    const hw = s.width / 2;
    const top = s.height - s.plate;
    const inner = corners ? hw - s.post : hw;
    const half = s.post / 2;
    const braceA = [-inner, s.sill];
    const braceB = [-half, s.railY];
    const ends = corners ? 0 : JOIN;
    if (door) {
      const dx = door.width / 2;
      const lintel = s.rail;
      let doorTop = door.height ? s.sill + door.height : top;
      if (doorTop + lintel > top - 0.08) doorTop = top;
      const railY = doorTop < top ? doorTop : s.railY;
      const railAt = railY + s.rail / 2;
      let x = Math.max(-inner + dx, Math.min(inner - dx, door.offset || 0));
      if (x - dx - s.post + inner < DOOR_MIN_BAY) x = -inner + dx;
      if (inner - (x + dx + s.post) < DOOR_MIN_BAY) x = inner - dx;
      const beams = [
        ...sillBeam(s, hw, ends),
        beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
        ...(corners ? [beam([-hw + half, s.sill], [-hw + half, top], s.post, s.depth, JOIN), beam([hw - half, s.sill], [hw - half, top], s.post, s.depth, JOIN)] : []),
      ];
      const panels = [];
      for (const side of [-1, 1]) {
        const edge = x + side * dx;
        if (Math.abs(edge - side * inner) < 1e-6) continue;
        const jamb = edge + side * s.post;
        beams.push(beam([edge + side * half, s.sill], [edge + side * half, top], s.post, s.depth, JOIN));
        const lo = Math.min(jamb, side * inner);
        const hi = Math.max(jamb, side * inner);
        if (simple) {
          panels.push(rect(lo, hi, s.sill, top));
          continue;
        }
        beams.push(beam([side * inner, railAt], [jamb, railAt], s.rail, s.depth - 0.01, JOIN));
        const lower = rect(lo, hi, s.sill, railY);
        if (hi - lo >= 0.7) {
          const a = [side * inner, s.sill];
          const b = [jamb, railY];
          beams.push(beam(a, b, s.brace, s.depth - 0.02, 0.12));
          panels.push(...splitByBrace(lower, a, b, s.brace));
        } else {
          panels.push(lower);
        }
        panels.push(rect(lo, hi, railY + s.rail, top));
      }
      if (doorTop < top) {
        beams.push(beam([x - dx, doorTop + lintel / 2], [x + dx, doorTop + lintel / 2], lintel, s.depth - 0.01, JOIN));
        panels.push(rect(x - dx, x + dx, doorTop + lintel, top));
      }
      return { beams, panels: usable(panels), opening: { x0: x - dx, x1: x + dx, y0: s.sill, y1: doorTop }, settings: s };
    }
    if (simple) {
      const beams = [
        ...sillBeam(s, hw, ends),
        beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
        ...(corners ? [beam([-hw + half, s.sill], [-hw + half, top], s.post, s.depth, JOIN), beam([hw - half, s.sill], [hw - half, top], s.post, s.depth, JOIN)] : []),
      ];
      return { beams, panels: usable([rect(-inner, inner, s.sill, top)]), settings: s };
    }
    const beams = [
      ...sillBeam(s, hw, ends),
      beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
      ...(corners ? [beam([-hw + half, s.sill], [-hw + half, top], s.post, s.depth, JOIN), beam([hw - half, s.sill], [hw - half, top], s.post, s.depth, JOIN)] : []),
      beam([0, s.sill], [0, top], s.post, s.depth, JOIN),
      beam([-inner, s.railY + s.rail / 2], [-half, s.railY + s.rail / 2], s.rail, s.depth - 0.01, JOIN),
      beam([half, s.railY + s.rail / 2], [inner, s.railY + s.rail / 2], s.rail, s.depth - 0.01, JOIN),
      beam(braceA, braceB, s.brace, s.depth - 0.02, 0.12),
    ];
    const panels = usable([
      ...splitByBrace(rect(-inner, -half, s.sill, s.railY), braceA, braceB, s.brace),
      rect(half, inner, s.sill, s.railY),
      rect(-inner, -half, s.railY + s.rail, top),
      rect(half, inner, s.railY + s.rail, top),
    ]);
    return { beams, panels, settings: s };
  }

  // The gable triangle above a wall of width s.width (no corner posts), under roof slabs whose underside
  // passes through the outer wall top (houseWidth / 2, s.height) at this pitch. It runs out to the roof
  // corners, over the corner posts of the long walls. A king post stands under the ridge beam (ridgeWidth),
  // and 2 braces form a V. The plaster is cut into convex panels around them. `backing` is the whole
  // triangle, for one plaster layer behind the panels, so no gap at a beam end shows through the house.
  // `simple: true` makes a plain gable: one panel, no king post or braces.
  function gable(s, houseWidth, pitch, ridgeWidth, { simple = false } = {}) {
    const hw = s.width / 2;
    const tan = Math.tan(pitch);
    const under = (x) => s.height + (houseWidth / 2 - Math.abs(x)) * tan;
    const king = ridgeWidth / 2;
    const apex = under(king);
    const corner = houseWidth / 2;
    const poly = [[-corner, s.height], [corner, s.height], [king, apex], [-king, apex]];
    if (simple) return { beams: [], panels: [poly], backing: [poly], settings: s };
    const beams = [beam([0, s.height], [0, apex], ridgeWidth, s.depth - 0.02, JOIN)];
    const panels = [];
    for (const side of [-1, 1]) {
      const xb = hw * 0.6;
      const a = [side * king, s.height];
      const b = [side * xb, under(xb) - 0.03];
      beams.push(beam(a, b, s.brace, s.depth - 0.03, 0.03));
      const half = clip(poly, (p) => side * p[0] - king);
      panels.push(...splitByBrace(half, a, b, s.brace));
    }
    return { beams, panels: usable(panels), backing: [poly], settings: s };
  }

  // A barn wall: sill, plate, posts, and one middle rail, with vertical board panels (convex rectangles)
  // between them. With a door, 2 jamb posts and a lintel frame the opening, and the rail stops at the jambs.
  const BARN = { width: 3.0, height: 2.6, sill: 0.22, plate: 0.2, post: 0.22, rail: 0.18, railY: 0.5, depth: 0.18, inset: 0.1, jamb: 0.18, lintel: 0.18 };

  function barnWall(s = BARN, { corners = true, door = null } = {}) {
    const hw = s.width / 2;
    const top = s.height - s.plate;
    const inner = corners ? hw - s.post : hw;
    const railAt = s.railY + s.rail / 2;
    const ends = corners ? 0 : JOIN;
    const beams = [
      ...sillBeam(s, hw, ends),
      beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
      ...(corners ? [beam([-hw + s.post / 2, s.sill], [-hw + s.post / 2, top], s.post, s.depth, JOIN), beam([hw - s.post / 2, s.sill], [hw - s.post / 2, top], s.post, s.depth, JOIN)] : []),
    ];
    const rows = [[s.sill, s.railY], [s.railY + s.rail, top]];
    const panels = [];
    let opening = null;
    let stop = s.post / 2;
    if (door) {
      const dx = door.width / 2;
      const lintelY = s.sill + door.height;
      stop = dx + s.jamb;
      beams.push(
        beam([-dx - s.jamb / 2, s.sill], [-dx - s.jamb / 2, top], s.jamb, s.depth, JOIN),
        beam([dx + s.jamb / 2, s.sill], [dx + s.jamb / 2, top], s.jamb, s.depth, JOIN),
        beam([-dx, lintelY + s.lintel / 2], [dx, lintelY + s.lintel / 2], s.lintel, s.depth - 0.01, JOIN),
      );
      panels.push(rect(-dx, dx, lintelY + s.lintel, top));
      opening = { x0: -dx, x1: dx, y0: s.sill, y1: lintelY };
    } else {
      beams.push(beam([0, s.sill], [0, top], s.post, s.depth, JOIN));
    }
    beams.push(beam([-inner, railAt], [-stop, railAt], s.rail, s.depth - 0.01, JOIN), beam([stop, railAt], [inner, railAt], s.rail, s.depth - 0.01, JOIN));
    for (const [y0, y1] of rows) panels.push(rect(-inner, -stop, y0, y1), rect(stop, inner, y0, y1));
    return { beams, panels: usable(panels), opening, settings: s };
  }

  // The barn gable triangle above a wall of width s.width, under the roof (as in `gable`). A king post stands
  // under the ridge. With a loft opening, 2 short posts, a sill, and a lintel frame it, and the king post
  // starts on the lintel. The board panels are convex polygons around the frame, cut by the roof line.
  // As `gable`, the triangle runs out to the roof corners, and `backing` fills it behind the panels (around
  // the loft opening, which stays open).
  function barnGable(s, houseWidth, pitch, ridgeWidth, loft = null) {
    const tan = Math.tan(pitch);
    const under = (x) => s.height + (houseWidth / 2 - Math.abs(x)) * tan;
    const king = ridgeWidth / 2;
    const apex = under(king);
    const corner = houseWidth / 2;
    const poly = [[-corner, s.height], [corner, s.height], [king, apex], [-king, apex]];
    const beams = [];
    let panels;
    let backing = [poly];
    let opening = null;
    if (!loft) {
      beams.push(beam([0, s.height], [0, apex], ridgeWidth, s.depth - 0.02, JOIN));
      panels = [clip(poly, (p) => -p[0] - king), clip(poly, (p) => p[0] - king)];
    } else {
      const lx = loft.width / 2;
      const frame = lx + s.jamb;
      const y0 = s.height + loft.sill;
      const y1 = y0 + loft.height;
      const lintelTop = y1 + s.lintel;
      beams.push(
        beam([-lx - s.jamb / 2, s.height], [-lx - s.jamb / 2, lintelTop], s.jamb, s.depth - 0.02, [JOIN, 0]),
        beam([lx + s.jamb / 2, s.height], [lx + s.jamb / 2, lintelTop], s.jamb, s.depth - 0.02, [JOIN, 0]),
        beam([-lx, y0 - s.lintel / 2], [lx, y0 - s.lintel / 2], s.lintel, s.depth - 0.03, JOIN),
        beam([-lx, y1 + s.lintel / 2], [lx, y1 + s.lintel / 2], s.lintel, s.depth - 0.03, JOIN),
        beam([0, lintelTop], [0, apex], ridgeWidth, s.depth - 0.02, JOIN),
      );
      const above = clip(poly, (p) => p[1] - lintelTop);
      panels = [
        clip(poly, (p) => -p[0] - frame),
        clip(poly, (p) => p[0] - frame),
        rect(-lx, lx, s.height, y0 - s.lintel),
        clip(clip(above, (p) => -p[0] - king), (p) => p[0] + lx),
        clip(clip(above, (p) => p[0] - king), (p) => lx - p[0]),
      ];
      opening = { x0: -lx, x1: lx, y0, y1 };
      backing = usable([
        clip(poly, (p) => -p[0] - lx),
        clip(poly, (p) => p[0] - lx),
        clip(clip(clip(poly, (p) => y0 - p[1]), (p) => p[0] + lx), (p) => lx - p[0]),
        clip(clip(clip(poly, (p) => p[1] - y1), (p) => p[0] + lx), (p) => lx - p[0]),
      ]);
    }
    return { beams, panels: usable(panels), backing, opening, settings: s };
  }

  // A piece of wall with one window: sill, plate, posts, a rail under and a rail over the window across the
  // full width, and 2 short studs at the sides of the window between the rails. The panels are convex
  // rectangles around the window frame. win: { width, height, sill } (sill = height of the opening bottom).
  function windowWall(s, win, { corners = true, stud = 0.16 } = {}) {
    const hw = s.width / 2;
    const top = s.height - s.plate;
    const inner = corners ? hw - s.post : hw;
    const wx = win.width / 2;
    const y0 = win.sill;
    const y1 = y0 + win.height;
    const ends = corners ? 0 : JOIN;
    const beams = [
      ...sillBeam(s, hw, ends),
      beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
      ...(corners ? [beam([-hw + s.post / 2, s.sill], [-hw + s.post / 2, top], s.post, s.depth, JOIN), beam([hw - s.post / 2, s.sill], [hw - s.post / 2, top], s.post, s.depth, JOIN)] : []),
      beam([-inner, y0 - s.rail / 2], [inner, y0 - s.rail / 2], s.rail, s.depth - 0.01, JOIN),
      beam([-inner, y1 + s.rail / 2], [inner, y1 + s.rail / 2], s.rail, s.depth - 0.01, JOIN),
      beam([-wx - stud / 2, y0], [-wx - stud / 2, y1], stud, s.depth - 0.02, JOIN),
      beam([wx + stud / 2, y0], [wx + stud / 2, y1], stud, s.depth - 0.02, JOIN),
    ];
    const panels = usable([
      rect(-inner, inner, s.sill, y0 - s.rail),
      rect(-inner, -wx - stud, y0, y1),
      rect(wx + stud, inner, y0, y1),
      rect(-inner, inner, y1 + s.rail, top),
    ]);
    return { beams, panels, opening: { x0: -wx, x1: wx, y0, y1 }, settings: s };
  }

  // A board wall, as on the cube-house reference: plate, corner posts (with corners), and a framed door or a
  // framed window, with board panels (convex rectangles) between them, and no rails, braces, or middle post.
  // door: { width, height, offset }, with jamb posts from the sill to the plate and a lintel at the door top.
  // win: { width, height, sill, offset } (sill: the opening bottom above the wall sill), framed by 4 thin trim
  // pieces. opening.kind is 'door' or 'window'.
  function boardWall(s, { corners = true, door = null, win = null } = {}) {
    const hw = s.width / 2;
    const top = s.height - s.plate;
    const inner = corners ? hw - s.post : hw;
    const half = s.post / 2;
    const ends = corners ? 0 : JOIN;
    const beams = [
      ...sillBeam(s, hw, ends),
      beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
      ...(corners ? [beam([-hw + half, s.sill], [-hw + half, top], s.post, s.depth, JOIN), beam([hw - half, s.sill], [hw - half, top], s.post, s.depth, JOIN)] : []),
    ];
    if (!door && win) {
      const trim = 0.09;
      const wx = win.width / 2;
      const x = Math.max(-inner + wx + trim + 0.1, Math.min(inner - wx - trim - 0.1, win.offset || 0));
      const y0 = s.sill + win.sill;
      const y1 = Math.min(y0 + win.height, top - trim - 0.05);
      const [l, r, b, t] = [x - wx - trim, x + wx + trim, y0 - trim, y1 + trim];
      beams.push(
        beam([x - wx - trim / 2, b], [x - wx - trim / 2, t], trim, s.depth - 0.04),
        beam([x + wx + trim / 2, b], [x + wx + trim / 2, t], trim, s.depth - 0.04),
        beam([x - wx, y0 - trim / 2], [x + wx, y0 - trim / 2], trim, s.depth - 0.05, JOIN),
        beam([x - wx, y1 + trim / 2], [x + wx, y1 + trim / 2], trim, s.depth - 0.05, JOIN),
      );
      const panels = [rect(-inner, l, s.sill, top), rect(r, inner, s.sill, top), rect(l, r, s.sill, b), rect(l, r, t, top)];
      return { beams, panels: usable(panels), opening: { x0: x - wx, x1: x + wx, y0, y1, kind: 'window' }, settings: s };
    }
    if (!door) return { beams, panels: usable([rect(-inner, inner, s.sill, top)]), opening: null, settings: s };
    const dx = door.width / 2;
    const lintel = s.rail;
    let doorTop = s.sill + door.height;
    if (doorTop + lintel > top - 0.08) doorTop = top;
    const x = Math.max(-inner + dx + s.post, Math.min(inner - dx - s.post, door.offset || 0));
    const left = x - dx - s.post;
    const right = x + dx + s.post;
    beams.push(
      beam([x - dx - half, s.sill], [x - dx - half, top], s.post, s.depth, JOIN),
      beam([x + dx + half, s.sill], [x + dx + half, top], s.post, s.depth, JOIN),
    );
    const panels = [rect(-inner, left, s.sill, top), rect(right, inner, s.sill, top)];
    if (doorTop < top) {
      beams.push(beam([x - dx, doorTop + lintel / 2], [x + dx, doorTop + lintel / 2], lintel, s.depth - 0.01, JOIN));
      panels.push(rect(x - dx, x + dx, doorTop + lintel, top));
    }
    return { beams, panels: usable(panels), opening: { x0: x - dx, x1: x + dx, y0: s.sill, y1: doorTop, kind: 'door' }, settings: s };
  }

  // A wall with any number of doors and windows (random houses). openings: { kind: 'door' | 'window', x,
  // width, height, sill (windows, above the wall sill), hinges (doors), open (no leaf or sash) }. Doors get jamb posts from the sill to
  // the plate and a lintel at the door top; windows get 4 trim pieces. The bays between the frames are:
  // - 'board': one panel each (horizontal boards), no rails or braces.
  // - 'vertical': a rail at railY (vertical boards, barn style).
  // - 'timber': a rail at the door top (or at railY without a door), a middle post in bays wider than 1.3 m,
  //   and with braces 'up' or 'down' a brace in each lower bay at least 0.7 m wide, leaning to the wall center.
  // Bays narrower than 0.45 m get no rail or brace (one full-height panel), so no short rail pieces show.
  // Returns the openings with their final size in the wall plane (x0, x1, y0, y1). s.jamb and s.lintel (if set)
  // are the door jamb and lintel sizes; else the post and the rail.
  function openWall(s, { corners = true, style = 'timber', openings = [], braces = 'up' } = {}) {
    const hw = s.width / 2;
    const top = s.height - s.plate;
    const inner = corners ? hw - s.post : hw;
    const half = s.post / 2;
    const ends = corners ? 0 : JOIN;
    const trim = style === 'timber' ? 0.12 : 0.09;
    const lintel = s.lintel ?? s.rail;
    const jamb = s.jamb ?? s.post;
    const beams = [
      ...sillBeam(s, hw, ends),
      beam([-hw, top + s.plate / 2], [hw, top + s.plate / 2], s.plate, s.depth, ends),
      ...(corners ? [beam([-hw + half, s.sill], [-hw + half, top], s.post, s.depth, JOIN), beam([hw - half, s.sill], [hw - half, top], s.post, s.depth, JOIN)] : []),
    ];
    const panels = [];
    const frames = [];
    const out = [];
    let railY = s.railY;
    for (const o of [...openings].sort((a, b) => a.x - b.x)) {
      const dx = o.width / 2;
      if (o.kind === 'door') {
        let y1 = s.sill + o.height;
        if (y1 + lintel > top - 0.08) y1 = top;
        beams.push(beam([o.x - dx - jamb / 2, s.sill], [o.x - dx - jamb / 2, top], jamb, s.depth, JOIN), beam([o.x + dx + jamb / 2, s.sill], [o.x + dx + jamb / 2, top], jamb, s.depth, JOIN));
        if (y1 < top) {
          beams.push(beam([o.x - dx, y1 + lintel / 2], [o.x + dx, y1 + lintel / 2], lintel, s.depth - 0.01, JOIN));
          panels.push(rect(o.x - dx, o.x + dx, y1 + lintel, top));
          if (style === 'timber') railY = y1;
        }
        frames.push([o.x - dx - jamb, o.x + dx + jamb]);
        out.push({ kind: 'door', x0: o.x - dx, x1: o.x + dx, y0: s.sill, y1, hinges: !!o.hinges, open: !!o.open });
      } else {
        const y0 = s.sill + o.sill;
        const y1 = Math.min(y0 + o.height, top - trim - 0.05);
        const [l, r, b, t] = [o.x - dx - trim, o.x + dx + trim, y0 - trim, y1 + trim];
        // In a timber wall the window sides are full-height studs, so every plaster edge meets a beam (the
        // plaster paints a shadow along its edges); in board walls they are short trim pieces.
        const [sb, st, ext] = style === 'timber' ? [s.sill, top, JOIN] : [b, t, 0];
        beams.push(
          beam([o.x - dx - trim / 2, sb], [o.x - dx - trim / 2, st], trim, s.depth - 0.04, ext),
          beam([o.x + dx + trim / 2, sb], [o.x + dx + trim / 2, st], trim, s.depth - 0.04, ext),
          beam([o.x - dx, y0 - trim / 2], [o.x + dx, y0 - trim / 2], trim, s.depth - 0.05, JOIN),
          beam([o.x - dx, y1 + trim / 2], [o.x + dx, y1 + trim / 2], trim, s.depth - 0.05, JOIN),
        );
        const [pl, pr] = style === 'timber' ? [o.x - dx, o.x + dx] : [l, r];
        panels.push(rect(pl, pr, s.sill, b), rect(pl, pr, t, top));
        frames.push([l, r]);
        out.push({ kind: 'window', x0: o.x - dx, x1: o.x + dx, y0, y1, open: !!o.open });
      }
    }
    const edges = [-inner, ...frames.flat(), inner];
    for (let i = 0; i < edges.length; i += 2) {
      const [lo, hi] = [edges[i], edges[i + 1]];
      if (hi - lo < 0.02) continue;
      let bays = [[lo, hi]];
      if (style === 'timber' && hi - lo > 1.3) {
        const mid = (lo + hi) / 2;
        beams.push(beam([mid, s.sill], [mid, top], s.post, s.depth, JOIN));
        bays = [[lo, mid - half], [mid + half, hi]];
      }
      for (const [a, b] of bays) {
        if (style === 'board' || b - a < 0.45) {
          panels.push(rect(a, b, s.sill, top));
          continue;
        }
        const ry = style === 'vertical' ? s.railY : railY;
        beams.push(beam([a, ry + s.rail / 2], [b, ry + s.rail / 2], s.rail, s.depth - 0.01, JOIN));
        const lower = rect(a, b, s.sill, ry);
        if (style === 'timber' && braces !== 'none' && b - a >= 0.7) {
          const left = (a + b) / 2 < 0;
          const [outerX, innerX] = left ? [a, b] : [b, a];
          const [p, q] = braces === 'up' ? [[outerX, s.sill], [innerX, ry]] : [[innerX, s.sill], [outerX, ry]];
          beams.push(beam(p, q, s.brace, s.depth - 0.02, 0.12));
          panels.push(...splitByBrace(lower, p, q, s.brace));
        } else {
          panels.push(lower);
        }
        panels.push(rect(a, b, ry + s.rail, top));
      }
    }
    return { beams, panels: usable(panels), openings: out, settings: s };
  }

  // Triangles of a convex, counterclockwise panel at depth z, with the distance from each vertex to each
  // panel edge (up to 6), divided by a factor for the edge type: `bottom` for edges below the panel, 1 for
  // edges above it, `side` for the others. Unused slots are 100.
  function panelData(poly, z, bottom = 1.6, sideFactor = 0.6) {
    const edges = poly.map((a, i) => {
      const b = poly[(i + 1) % poly.length];
      const e = sub(b, a);
      const l = Math.hypot(e[0], e[1]);
      const inward = [-e[1] / l, e[0] / l];
      const scale = -inward[1] < -0.5 ? bottom : -inward[1] > 0.5 ? 1 : sideFactor;
      return { a, inward, scale };
    });
    const distances = (p) => {
      const out = new Array(6).fill(100);
      edges.slice(0, 6).forEach((e, i) => (out[i] = dot(sub(p, e.a), e.inward) / e.scale));
      return out;
    };
    const positions = [];
    const edgeA = [];
    const edgeB = [];
    for (let i = 1; i < poly.length - 1; i++) {
      for (const p of [poly[0], poly[i], poly[i + 1]]) {
        const d = distances(p);
        positions.push(p[0], p[1], z);
        edgeA.push(d[0], d[1], d[2]);
        edgeB.push(d[3], d[4], d[5]);
      }
    }
    return { positions, edgeA, edgeB };
  }

  globalThis.WALL = { DEFAULT, BARN, JOIN, layout, gable, barnWall, barnGable, windowWall, boardWall, openWall, clip, grow, area, panelData, rect };
})();

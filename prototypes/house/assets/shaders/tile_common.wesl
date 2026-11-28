// One roof tile, only in the shader, on the top face of a flat slab. Tile coordinates: u along the ridge
// (object z) and v down the slope (object x). The tile is a quad with rounded corners that narrows only near
// its bottom, from its signed distance d (negative inside).
// Grid mode: staggered rows down the slope, closer together than the tile height; the visible tile is the
// one from the highest row that contains the pixel. Row mode: the mesh is one row strip, the tiles fit its
// length, and pixels outside the tiles are cut away.
import super::noise::{hash3, noise3, fbm3};

struct TileShared {
    color: vec3<f32>,
    radius: f32,
    gap_color: vec3<f32>,
    edge_dark: f32,
    line_color: vec3<f32>,
    bevel: f32,
    size: vec2<f32>,
    bevel_strength: f32,
    tilt: f32,
    shadow_offset: f32,
    shadow_softness: f32,
    shadow_strength: f32,
    taper: f32,
    side_jitter: f32,
    seed: f32,
    noise: f32,
    noise_scale: f32,
    exposure: f32,
    gap: f32,
    color_var: f32,
    tilt_var: f32,
    row_wave: f32,
    curve: f32,
    hue_var: f32,
    lines: f32,
    line_width: f32,
    line_wobble: f32,
    line_scale: f32,
    width_var: f32,
    line_strength: f32,
    gradient: f32,
}

struct TileOwn {
    grid: f32,
    row_mode: f32,
    row_index: f32,
    row_half: f32,
    row_height: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> tile: TileShared;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> own: TileOwn;

struct Tile {
    center: vec2<f32>,
    width: f32,
    ends: vec2<f32>,
    k: vec3<f32>,
}

struct Hit {
    d: f32,
    q: vec2<f32>,
    k: vec3<f32>,
    width: f32,
    ends: vec2<f32>,
    row: f32,
}

fn modp(x: f32, y: f32) -> f32 {
    return x - y * floor(x / y);
}

// In row mode the strip can be shorter than a tile (the short top row at the ridge).
fn tile_height() -> f32 {
    if (own.row_mode > 0.5 && own.row_height > 0.0) {
        return own.row_height;
    }
    return tile.size.y;
}

fn hex_distance(p: vec2<f32>, corners: array<vec2<f32>, 6>) -> f32 {
    var v = corners;
    var dist = dot(p - v[0], p - v[0]);
    var s = 1.0;
    var j = 5;
    for (var i = 0; i < 6; i++) {
        let e = v[j] - v[i];
        let w = p - v[i];
        let m = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
        dist = min(dist, dot(m, m));
        let c1 = p.y >= v[i].y;
        let c2 = p.y < v[j].y;
        let c3 = e.x * w.y > e.y * w.x;
        if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) {
            s = -s;
        }
        j = i;
    }
    return s * sqrt(dist);
}

// Full width with straight sides for most of the height. Only over the lowest part (curve times the height)
// do the sides go inward, by the taper plus a random amount for each side. `ends` marks strip ends, which
// keep their outer side straight.
fn tile_shape(q: vec2<f32>, k: vec3<f32>, width: f32, ends: vec2<f32>) -> f32 {
    if (width <= 0.0) {
        return 1e5;
    }
    let h = tile_height();
    let r = min(tile.radius, 0.25 * min(width, h));
    let hw = 0.5 * width - r;
    let hh = 0.5 * h - r;
    let start = hh - tile.curve * h;
    let in_l = (1.0 - ends.x) * (tile.taper + hash3(k) * tile.side_jitter) * 0.5 * width;
    let in_r = (1.0 - ends.y) * (tile.taper + hash3(k + 2.9) * tile.side_jitter) * 0.5 * width;
    let v = array<vec2<f32>, 6>(vec2(-hw, -hh), vec2(hw, -hh), vec2(hw, start), vec2(hw - in_r, hh), vec2(-hw + in_l, hh), vec2(-hw, start));
    return hex_distance(q, v) - r;
}

// In row mode the pitch is stretched a little, so a whole number of tiles fits the strip.
fn row_pitch() -> f32 {
    let pitch = tile.size.x + tile.gap;
    if (own.row_mode < 0.5) {
        return pitch;
    }
    return 2.0 * own.row_half / max(1.0, floor(2.0 * own.row_half / pitch + 0.5));
}

// Tile (row, col) lies between edges col and col + 1, so a random edge makes one tile wider and its neighbor
// narrower. Every second row is shifted by half a tile. In row mode, edges closer than 0.6 tile to a strip end
// move onto the end.
fn row_edge(row: f32, i: f32) -> f32 {
    let pitch = row_pitch();
    let j = hash3(vec3(row * 1.17 + 0.31, i * 0.73 + 0.57, tile.seed * 0.37 + 5.1)) - 0.5;
    if (own.row_mode < 0.5) {
        return (i - 0.5) * pitch + modp(row, 2.0) * 0.5 * pitch + j * tile.width_var * pitch;
    }
    var e = -own.row_half + (i + 0.5 * modp(row, 2.0)) * pitch + j * tile.width_var * pitch;
    if (e + own.row_half < 0.6 * pitch) {
        e = -own.row_half;
    }
    if (own.row_half - e < 0.6 * pitch) {
        e = own.row_half;
    }
    return clamp(e, -own.row_half, own.row_half);
}

fn tile_at(row: f32, col: f32) -> Tile {
    var t: Tile;
    t.k = vec3(row * 1.17 + 0.31, col * 0.73 + 0.57, tile.seed * 0.37 + 0.11);
    t.ends = vec2(0.0);
    if (own.grid < 0.5) {
        t.center = vec2(0.0);
        t.width = tile.size.x;
        return t;
    }
    let a = row_edge(row, col);
    let b = row_edge(row, col + 1.0);
    if (own.row_mode > 0.5) {
        t.ends = vec2(select(0.0, 1.0, a <= -own.row_half + 1e-4), select(0.0, 1.0, b >= own.row_half - 1e-4));
    }
    let left = a + (1.0 - t.ends.x) * 0.5 * tile.gap;
    let right = b - (1.0 - t.ends.y) * 0.5 * tile.gap;
    t.width = select(-1.0, right - left, right - left > 0.02);
    var y = row * tile.exposure + 0.5 * tile.size.y;
    if (own.row_mode > 0.5) {
        y = (row - own.row_index) * tile.exposure;
    }
    t.center = vec2(0.5 * (left + right), y + (hash3(t.k + 8.1) - 0.5) * tile.row_wave);
    return t;
}

fn tile_distance(p: vec2<f32>, t: Tile) -> f32 {
    return tile_shape(p - t.center, t.k, t.width, t.ends);
}

// The rows that can touch p.
fn tile_range(p: vec2<f32>, extra_up: f32) -> vec2<f32> {
    if (own.grid < 0.5) {
        return vec2(0.0);
    }
    if (own.row_mode > 0.5) {
        return vec2(own.row_index - 1.0, own.row_index);
    }
    let r0 = floor((p.y - tile.size.y - tile.row_wave - extra_up) / tile.exposure);
    let r1 = floor((p.y + tile.row_wave) / tile.exposure);
    return vec2(r0, r1);
}

fn tile_column(p: vec2<f32>, row: f32) -> f32 {
    if (own.grid < 0.5) {
        return 0.0;
    }
    let pitch = row_pitch();
    if (own.row_mode > 0.5) {
        return floor((p.x + own.row_half) / pitch - 0.5 * modp(row, 2.0));
    }
    return floor((p.x - modp(row, 2.0) * 0.5 * pitch) / pitch + 0.5);
}

fn column_spread() -> f32 {
    if (own.grid < 0.5) {
        return 0.0;
    }
    return select(1.0, 2.0, own.row_mode > 0.5);
}

// The visible tile at p: the one from the highest row (smallest row number) that contains p. If no tile
// contains p, the nearest tile, so its edge can be antialiased. row is 1e5 when p is on the underlay.
fn find_tile(p: vec2<f32>) -> Hit {
    var hit: Hit;
    hit.d = 1e5;
    hit.row = 1e5;
    let range = tile_range(p, 0.0);
    let spread = column_spread();
    let first = select(range.x, range.y, own.row_mode > 0.5);
    for (var r = first; r <= range.y; r += 1.0) {
        let c0 = tile_column(p, r);
        for (var c = c0 - spread; c <= c0 + spread; c += 1.0) {
            let t = tile_at(r, c);
            let d = tile_distance(p, t);
            var better = hit.row > 1e4 && d < hit.d;
            if (d < 0.0) {
                better = hit.row > 1e4 || r < hit.row;
            }
            if (better) {
                hit.d = d;
                hit.q = p - t.center;
                hit.k = t.k;
                hit.width = t.width;
                hit.ends = t.ends;
                hit.row = select(1e5, r, d < 0.0);
            }
        }
    }
    return hit;
}

// The shadow on p from the tiles of rows above the visible row: each tile shape, moved down the slope by the
// shadow offset and blurred.
fn tile_shadow(p: vec2<f32>, visible_row: f32) -> f32 {
    if (own.row_mode > 0.5) {
        return 0.0;
    }
    var s = 0.0;
    let range = tile_range(p, tile.shadow_offset);
    var last = min(visible_row - 1.0, range.y);
    if (own.grid < 0.5) {
        last = select(-1.0, 0.0, visible_row > 1e4);
    }
    let spread = column_spread();
    for (var r = range.x; r <= last; r += 1.0) {
        let c0 = tile_column(p, r);
        for (var c = c0 - spread; c <= c0 + spread; c += 1.0) {
            let d = tile_distance(p - vec2(0.0, tile.shadow_offset), tile_at(r, c));
            s = max(s, 1.0 - smoothstep(0.0, tile.shadow_softness, d));
        }
    }
    return s;
}

// The distance to the nearest tile edge that can be seen: edges of the visible tile and of tiles in the same
// or higher rows.
fn tile_edge(p: vec2<f32>, hit: Hit) -> f32 {
    var e = abs(hit.d);
    if (own.grid < 0.5) {
        return e;
    }
    let range = tile_range(p, 0.0);
    let first = select(range.x, range.y, own.row_mode > 0.5);
    let spread = column_spread();
    for (var r = first; r <= min(hit.row, range.y); r += 1.0) {
        let c0 = tile_column(p, r);
        for (var c = c0 - spread; c <= c0 + spread; c += 1.0) {
            e = min(e, abs(tile_distance(p, tile_at(r, c))));
        }
    }
    return e;
}

// The width of the tile's own lines in pixels; px is the size of a pixel in tile coordinates.
fn line_width(uv: vec2<f32>, px: f32) -> f32 {
    if (tile.lines < 0.5) {
        return 0.0;
    }
    let w = tile.line_width * max(0.2, 1.0 + tile.line_wobble * (2.0 * noise3(vec3(uv * tile.line_scale, 0.0)) - 1.0));
    return min(w, 0.12 * tile.exposure / px);
}

fn is_cut(hit: Hit, px: f32, w: f32) -> bool {
    return own.row_mode > 0.5 && hit.d / px > 0.5 * w + 1.0;
}

fn tile_surface(uv: vec2<f32>, px: f32, hit: Hit, w: f32) -> vec3<f32> {
    let inside = 1.0 - smoothstep(-px, px, hit.d);
    let shadow = tile_shadow(uv, hit.row) * tile.shadow_strength;
    let under = tile.gap_color * (1.0 - shadow);
    let rim = 1.0 - smoothstep(0.0, tile.bevel, -hit.d);
    let grain = fbm3(vec3(hit.q * tile.noise_scale, 0.0) + hit.k * 13.0) - 0.5;
    let turn = (hash3(hit.k + 3.3) - 0.5) * 1.2;
    let ramp = clamp(dot(hit.q / vec2(max(hit.width, 0.01), tile_height()), vec2(sin(turn), cos(turn))) + 0.5, 0.0, 1.0);
    let gradient = 1.0 + tile.gradient * (2.0 * ramp - 1.0);
    let light = 1.0 + tile.color_var * (2.0 * hash3(hit.k + 5.7) - 1.0);
    let hue = 1.0 + tile.hue_var * (2.0 * vec3(hash3(hit.k + 6.3), hash3(hit.k + 7.1), hash3(hit.k + 8.9)) - 1.0);
    let body = tile.color * light * hue * gradient * (1.0 - rim * tile.edge_dark) * (1.0 + grain * tile.noise) * (1.0 - shadow);
    var c = mix(under, body, inside);
    if (tile.lines > 0.5) {
        let line = 1.0 - smoothstep(0.5 * w - 0.75, 0.5 * w + 0.75, tile_edge(uv, hit) / px);
        c = mix(c, tile.line_color, line * tile.line_strength);
    }
    return c;
}

// Near its edge the normal tilts outward (a rounded bevel), and the whole tile leans with its lower edge up.
fn tile_normal(normal: vec3<f32>, hit: Hit, axis_u: vec3<f32>, axis_v: vec3<f32>) -> vec3<f32> {
    if (hit.d > 0.0) {
        return normal;
    }
    let e = 0.001;
    let g = vec2(
        tile_shape(hit.q + vec2(e, 0.0), hit.k, hit.width, hit.ends) - tile_shape(hit.q - vec2(e, 0.0), hit.k, hit.width, hit.ends),
        tile_shape(hit.q + vec2(0.0, e), hit.k, hit.width, hit.ends) - tile_shape(hit.q - vec2(0.0, e), hit.k, hit.width, hit.ends),
    ) / (2.0 * e);
    let rim = 1.0 - smoothstep(0.0, tile.bevel, -hit.d);
    let tilt = tile.tilt + tile.tilt_var * (2.0 * hash3(hit.k + 11.3) - 1.0);
    let lean = tile.tilt_var * (2.0 * hash3(hit.k + 13.9) - 1.0);
    return normalize(normal + (g.x * axis_u + g.y * axis_v) * rim * tile.bevel_strength - axis_v * tilt + axis_u * lean);
}

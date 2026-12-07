//! Shared drawing kit: void black, drifting stars, grain, a Gargantua-style hole, ripple rings.
//! Everything is a pure function of time t (seconds). No RNG, no wall clock.
use fframes::Svgr;

pub type S = Svgr<'static>;

pub const VOID: &str = "#02030A";
pub const IVORY: &str = "#EFE8D8";
pub const AMBER: &str = "#F0A84C";
pub const EMBER: &str = "#E2603A";
pub const ICE: &str = "#9BD4F2";
pub const MUTED: &str = "#9AA3B8";
pub const DIM: &str = "#4B5368";
pub const PANEL: &str = "#0A0E1A";
pub const REG: &str = "KF Inter Regular";
pub const SEMI: &str = "KF Inter SemiBold";
pub const XB: &str = "KF Inter ExtraBold";

pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn prog(t: f32, a: f32, b: f32) -> f32 { clamp01((t - a) / (b - a)) }
pub fn eo(x: f32) -> f32 { let x = clamp01(x); if x >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * x) } }
pub fn io(x: f32) -> f32 { let x = clamp01(x); if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 } }
pub fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
pub fn en(t: f32, a: f32, d: f32) -> f32 { eo(prog(t, a, a + d)) }
pub fn ex(t: f32, a: f32, d: f32) -> f32 { 1.0 - io(prog(t, a, a + d)) }
pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E3779B1); x ^= x >> 15; x = x.wrapping_mul(0x85EBCA6B); x ^= x >> 13; x = x.wrapping_mul(0xC2B2AE35); x ^= x >> 16;
    (x & 0xFFFFFF) as f32 / 16777216.0
}

pub fn tx(x: f32, y: f32, size: f32, font: &str, fill: &str, anchor: &str, o: f32, s: &str) -> S {
    fframes::svgr!(<text x={x} y={y} font-size={size} font-family={font.to_owned()} font-weight="400" fill={fill.to_owned()} text-anchor={anchor.to_owned()} opacity={o}>{s.to_owned()}</text>)
}
pub fn txr(x: f32, y: f32, size: f32, font: &str, fill: &str, anchor: &str, k: f32, dy: f32, s: &str) -> S {
    tx(x, y + (1.0 - k) * dy, size, font, fill, anchor, k, s)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32, rx: f32, fill: &str, o: f32) -> S {
    let w = w.max(0.01); let h = h.max(0.01);
    fframes::svgr!(<rect x={x} y={y} width={w} height={h} rx={rx} fill={fill.to_owned()} opacity={o}/>)
}
pub fn frame(x: f32, y: f32, w: f32, h: f32, rx: f32, fill: &str, stroke: &str, sw: f32, o: f32) -> S {
    let w = w.max(0.01); let h = h.max(0.01);
    fframes::svgr!(<rect x={x} y={y} width={w} height={h} rx={rx} fill={fill.to_owned()} stroke={stroke.to_owned()} stroke-width={sw} opacity={o}/>)
}
pub fn circ(cx: f32, cy: f32, r: f32, fill: &str, stroke: &str, sw: f32, o: f32) -> S {
    let r = r.max(0.01);
    fframes::svgr!(<circle cx={cx} cy={cy} r={r} fill={fill.to_owned()} stroke={stroke.to_owned()} stroke-width={sw} opacity={o}/>)
}
pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, col: &str, sw: f32, o: f32) -> S {
    fframes::svgr!(<line x1={x1} y1={y1} x2={x2} y2={y2} stroke={col.to_owned()} stroke-width={sw} stroke-linecap="round" opacity={o}/>)
}
pub fn dline(x1: f32, y1: f32, x2: f32, y2: f32, col: &str, sw: f32, o: f32) -> S {
    fframes::svgr!(<line x1={x1} y1={y1} x2={x2} y2={y2} stroke={col.to_owned()} stroke-width={sw} stroke-dasharray="14 12" stroke-linecap="round" opacity={o}/>)
}
pub fn path_d(pts: &[(f32, f32)]) -> String {
    let mut s = String::new();
    for (i, (x, y)) in pts.iter().enumerate() { s.push_str(&format!("{}{:.2} {:.2} ", if i == 0 { "M" } else { "L" }, x, y)); }
    s
}
pub fn pline(pts: &[(f32, f32)], col: &str, sw: f32, o: f32) -> S {
    if pts.len() < 2 { return fframes::svgr!(<g/>); }
    fframes::svgr!(<path d={path_d(pts)} fill="none" stroke={col.to_owned()} stroke-width={sw} stroke-linecap="round" stroke-linejoin="round" opacity={o}/>)
}
pub fn dpline(pts: &[(f32, f32)], col: &str, sw: f32, o: f32) -> S {
    if pts.len() < 2 { return fframes::svgr!(<g/>); }
    fframes::svgr!(<path d={path_d(pts)} fill="none" stroke={col.to_owned()} stroke-width={sw} stroke-dasharray="14 12" stroke-linecap="round" stroke-linejoin="round" opacity={o}/>)
}
pub fn glowdot(x: f32, y: f32, r: f32, col: &str, o: f32) -> S {
    fframes::svgr!(<g>{circ(x, y, r * 2.6, col, "none", 0.0, 0.10 * o)}{circ(x, y, r * 1.6, col, "none", 0.0, 0.18 * o)}{circ(x, y, r, col, "none", 0.0, o)}</g>)
}
pub fn poly(pts: &[(f32, f32)], fill: &str, stroke: &str, sw: f32, o: f32) -> S {
    let d = format!("{}Z", path_d(pts));
    fframes::svgr!(<path d={d} fill={fill.to_owned()} stroke={stroke.to_owned()} stroke-width={sw} opacity={o}/>)
}
pub fn g(k: f32, dy: f32, kids: Vec<S>) -> S {
    fframes::svgr!(<g opacity={k} transform={format!("translate(0 {})", (1.0 - k) * dy)}>{kids}</g>)
}
pub fn arrow(x1: f32, y1: f32, x2: f32, y2: f32, col: &str, sw: f32, o: f32) -> S {
    let (dx, dy) = (x2 - x1, y2 - y1); let l = (dx * dx + dy * dy).sqrt().max(0.01);
    let (ux, uy) = (dx / l, dy / l); let h = sw * 3.2;
    let p = [(x2, y2), (x2 - ux * h - uy * h * 0.6, y2 - uy * h + ux * h * 0.6), (x2 - ux * h + uy * h * 0.6, y2 - uy * h - ux * h * 0.6)];
    let d = format!("{}Z", path_d(&p));
    fframes::svgr!(<g opacity={o}>{line(x1, y1, x2 - ux * h * 0.5, y2 - uy * h * 0.5, col, sw, 1.0)}<path d={d} fill={col.to_owned()}/></g>)
}
pub fn tick(cx: f32, cy: f32, s: f32, col: &str, k: f32) -> S {
    let len = 3.4 * s;
    let d = format!("M{} {} L{} {} L{} {}", cx - s, cy, cx - s * 0.25, cy + s * 0.75, cx + s * 1.05, cy - s * 0.8);
    fframes::svgr!(<path d={d} fill="none" stroke={col.to_owned()} stroke-width={s * 0.34} stroke-linecap="round" stroke-linejoin="round" stroke-dasharray={format!("{} {}", len, len)} stroke-dashoffset={(1.0 - clamp01(k)) * len} opacity={if k <= 0.0 { 0.0 } else { 1.0 }}/>)
}
pub fn cross(cx: f32, cy: f32, s: f32, col: &str, k: f32) -> S {
    let len = 6.0 * s;
    let d = format!("M{} {} L{} {} M{} {} L{} {}", cx - s, cy - s, cx + s, cy + s, cx + s, cy - s, cx - s, cy + s);
    fframes::svgr!(<path d={d} fill="none" stroke={col.to_owned()} stroke-width={s * 0.34} stroke-linecap="round" stroke-dasharray={format!("{} {}", len, len)} stroke-dashoffset={(1.0 - clamp01(k)) * len} opacity={if k <= 0.0 { 0.0 } else { 1.0 }}/>)
}

/// Void, drifting stars, grain, progress hairline. Moves every frame.
pub fn bg(t: f32, total: f32, seed: u32) -> S {
    let mut kids: Vec<S> = Vec::new();
    for i in 0..130u32 {
        let s = seed.wrapping_mul(977).wrapping_add(i);
        let depth = 0.25 + hash(s * 5 + 3) * 0.75;
        let x = (hash(s * 5 + 1) * 1920.0 - t * 9.0 * depth).rem_euclid(1920.0);
        let y = hash(s * 5 + 2) * 1080.0;
        let tw = 0.55 + 0.45 * (t * (0.5 + hash(s * 5 + 4) * 1.4) + i as f32).sin();
        let r = 0.7 + depth * 1.5;
        kids.push(circ(x, y, r, if i % 9 == 0 { AMBER } else { IVORY }, "none", 0.0, 0.18 + 0.55 * depth * tw));
    }
    let fr = (t * 30.0) as u32;
    for i in 0..46u32 {
        let n = fr.wrapping_mul(131).wrapping_add(i * 17);
        kids.push(rect(hash(n) * 1920.0, hash(n + 7919) * 1080.0, 2.0, 2.0, 0.0, IVORY, 0.05 + 0.06 * hash(n + 31)));
    }
    let w = 1920.0 * clamp01(t / total);
    fframes::svgr!(<g>
        <rect width="1920" height="1080" fill={VOID}/>
        {kids}
        <rect x="0" y="1076" width={w.max(0.01)} height="4" fill={AMBER} opacity="0.7"/>
    </g>)
}

/// Rings expanding from a point. Each ring starts 0.4 s after the previous.
pub fn ripples(cx: f32, cy: f32, t: f32, t0: f32, n: u32, maxr: f32, col: &str, o: f32) -> S {
    let mut kids = Vec::new();
    for k in 0..n {
        let age = t - t0 - k as f32 * 0.4;
        if age <= 0.0 { continue; }
        let p = clamp01(age / 3.2);
        let r = maxr * (1.0 - (1.0 - p).powi(3));
        let a = (1.0 - p).powi(2) * 0.85 * o;
        kids.push(circ(cx, cy, r.max(1.0), "none", col, 2.5 + 2.0 * (1.0 - p), a));
    }
    fframes::svgr!(<g>{kids}</g>)
}

/// Gargantua-style hole: soft glow, lensed halo, ember disc with moving highlights, photon ring.
pub fn hole(cx: f32, cy: f32, r: f32, t: f32, k: f32) -> S {
    let mut back = Vec::new();
    for i in 0..7 {
        back.push(circ(cx, cy, r * (1.5 + i as f32 * 0.55), AMBER, "none", 0.0, 0.012 * k));
    }
    // lensed halo (the far side of the disc bent over and under the hole)
    for (i, o) in [(1.0f32, 0.9f32), (1.07, 0.5), (1.16, 0.28), (1.3, 0.14)] {
        back.push(fframes::svgr!(<ellipse cx={cx} cy={cy} rx={r * 1.05 * i} ry={r * 1.12 * i} fill="none" stroke={AMBER.to_owned()} stroke-width={r * 0.05} opacity={o * k}/>));
    }
    let mut disc = Vec::new();
    let mut disc_front = Vec::new();
    let layers: [(f32, f32, &str, f32); 6] = [(2.1, 0.0, EMBER, 0.35), (2.6, 0.0, EMBER, 0.28), (3.1, 0.0, AMBER, 0.3), (3.6, 0.0, EMBER, 0.2), (4.2, 0.0, EMBER, 0.14), (1.7, 0.0, IVORY, 0.55)];
    for (j, (m, _, col, o)) in layers.iter().enumerate() {
        let rx = r * m; let ry = r * m * 0.085;
        let dash = format!("{} {}", 60.0 + 25.0 * j as f32, 20.0 + 9.0 * j as f32);
        let off = -t * (70.0 - 8.0 * j as f32);
        disc.push(fframes::svgr!(<ellipse cx={cx} cy={cy} rx={rx} ry={ry} fill="none" stroke={col.to_string()} stroke-width={r * 0.07} stroke-dasharray={dash.clone()} stroke-dashoffset={off} opacity={o * k}/>));
        disc.push(fframes::svgr!(<ellipse cx={cx} cy={cy} rx={rx} ry={ry} fill="none" stroke={col.to_string()} stroke-width={r * 0.022} opacity={o * 0.8 * k}/>));
        let d = format!("M{} {} A{} {} 0 0 0 {} {}", cx - rx, cy, rx, ry, cx + rx, cy);
        disc_front.push(fframes::svgr!(<path d={d.clone()} fill="none" stroke={col.to_string()} stroke-width={r * 0.07} stroke-dasharray={dash} stroke-dashoffset={off} opacity={o * k}/>));
        disc_front.push(fframes::svgr!(<path d={d} fill="none" stroke={col.to_string()} stroke-width={r * 0.022} opacity={o * 0.8 * k}/>));
    }
    fframes::svgr!(<g>
        {back}{disc}
        <circle cx={cx} cy={cy} r={r} fill={VOID.to_owned()} opacity={k}/>
        <circle cx={cx} cy={cy} r={r * 1.015} fill="none" stroke={IVORY.to_owned()} stroke-width={r * 0.018} opacity={0.75 * k}/>
        {disc_front}
    </g>)
}

pub fn scene_k(t: f32, dur: f32) -> f32 { en(t, 0.0, 0.4) * (1.0 - io(prog(t, dur - 0.45, dur))) }

//! Shared drawing kit for the three Illinois Physics in Lean films (1920x1080, 30 fps).
//! Everything is a pure function of time t (seconds): no RNG, no wall clock.
use fframes::Svgr;

pub type S = Svgr<'static>;

pub const NAVY0: &str = "#08111F";
pub const NAVY1: &str = "#13294B";
pub const EDGE: &str = "#27487A";
pub const IVORY: &str = "#F6F8FC";
pub const COPPER: &str = "#C84426";
pub const COPPER_HI: &str = "#F2784F";
pub const GREEN: &str = "#5FD3A0";
pub const MUTED: &str = "#9FB2CF";
pub const GRID: &str = "#172F55";
pub const REG: &str = "KF Inter Regular";
pub const SEMI: &str = "KF Inter SemiBold";
pub const XB: &str = "KF Inter ExtraBold";

pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn prog(t: f32, a: f32, b: f32) -> f32 { clamp01((t - a) / (b - a)) }
/// expo-out
pub fn eo(x: f32) -> f32 { let x = clamp01(x); if x >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * x) } }
/// cubic in-out
pub fn io(x: f32) -> f32 { let x = clamp01(x); if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 } }
/// out-back (small overshoot)
pub fn ob(x: f32) -> f32 { let x = clamp01(x); let c1 = 1.2; let c3 = c1 + 1.0; 1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2) }
pub fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
/// entrance factor: starts at `a`, takes `d` seconds
pub fn en(t: f32, a: f32, d: f32) -> f32 { eo(prog(t, a, a + d)) }
/// exit factor 1 -> 0 over [a, a+d]
pub fn ex(t: f32, a: f32, d: f32) -> f32 { 1.0 - io(prog(t, a, a + d)) }

pub fn tx(x: f32, y: f32, size: f32, font: &str, fill: &str, anchor: &str, o: f32, s: &str) -> S {
    fframes::svgr!(<text x={x} y={y} font-size={size} font-family={font.to_owned()} font-weight="400" fill={fill.to_owned()} text-anchor={anchor.to_owned()} opacity={o}>{s.to_owned()}</text>)
}
/// text that fades in while rising `dy` px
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
pub fn poly(pts: &[(f32, f32)], fill: &str, stroke: &str, sw: f32, o: f32) -> S {
    if pts.len() < 3 { return fframes::svgr!(<g/>); }
    let mut d = path_d(pts); d.push('Z');
    fframes::svgr!(<path d={d} fill={fill.to_owned()} stroke={stroke.to_owned()} stroke-width={sw} stroke-linejoin="round" opacity={o}/>)
}
pub fn g(k: f32, dy: f32, kids: Vec<S>) -> S {
    fframes::svgr!(<g opacity={k} transform={format!("translate(0 {})", (1.0 - k) * dy)}>{kids}</g>)
}
pub fn gs(k: f32, cx: f32, cy: f32, sc: f32, kids: Vec<S>) -> S {
    fframes::svgr!(<g opacity={k} transform={format!("translate({} {}) scale({}) translate({} {})", cx, cy, sc, -cx, -cy)}>{kids}</g>)
}
/// A tick that draws itself, k in 0..1.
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
/// Rounded panel.
pub fn card(x: f32, y: f32, w: f32, h: f32, o: f32) -> S { frame(x, y, w, h, 20.0, NAVY1, EDGE, 2.0, o) }

/// Background: navy, a slow dot lattice drifting, progress hairline. Moves every frame.
pub fn bg(t: f32, total: f32) -> S {
    let mut dots: Vec<S> = Vec::new();
    let off = (t * 14.0) % 120.0;
    for j in 0..10 {
        for i in 0..18 {
            let x = i as f32 * 120.0 - off + 60.0;
            let y = j as f32 * 120.0 + 20.0;
            let ph = (t * 0.7 + i as f32 * 0.35 + j as f32 * 0.5).sin() * 0.5 + 0.5;
            dots.push(fframes::svgr!(<circle cx={x} cy={y} r="2.2" fill="#2E558C" opacity={0.18 + 0.30 * ph}/>));
        }
    }
    let w = 1920.0 * clamp01(t / total);
    fframes::svgr!(<g>
        <rect width="1920" height="1080" fill={NAVY0}/>
        <rect y="0" width="1920" height="1080" fill="url(#none)" opacity="0"/>
        {dots}
        <rect x="0" y="1074" width="1920" height="6" fill={NAVY1}/>
        <rect x="0" y="1074" width={w.max(0.01)} height="6" fill={COPPER}/>
    </g>)
}
/// Persistent chrome: film tag top-left, private tag top-right.
pub fn chrome(tag: &str, t: f32) -> S {
    let k = en(t, 0.2, 0.6);
    fframes::svgr!(<g opacity={k}>
        {tx(80.0, 70.0, 26.0, SEMI, MUTED, "start", 1.0, tag)}
        {tx(1840.0, 70.0, 26.0, SEMI, MUTED, "end", 1.0, "Private preview")}
    </g>)
}
/// Scene head: big line + sub line.
pub fn head(t: f32, a: f32, big: &str, sub: &str) -> S {
    let k = en(t, a, 0.55); let k2 = en(t, a + 0.12, 0.55);
    fframes::svgr!(<g>
        {txr(120.0, 190.0, 72.0, XB, IVORY, "start", k, 40.0, big)}
        {txr(120.0, 252.0, 36.0, REG, MUTED, "start", k2, 30.0, sub)}
    </g>)
}
/// A fall-out for the whole scene at its end (and fade-in at start) so cuts never pop.
pub fn scene_k(t: f32, dur: f32) -> f32 { en(t, 0.0, 0.18) * (1.0 - io(prog(t, dur - 0.18, dur))) }

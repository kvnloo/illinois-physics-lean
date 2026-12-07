//! Film 1: "The wrong answer that looks right" (film-lean-misconceptions.mp4)
//! Every refuted pair comes from docs/data/paper-data.json (`wrongCode`), checked in check_data().
use crate::kit::*;

pub const BEAT: f32 = 0.75; // Clean Soul has no reliable grid (fit residual 166 ms): cuts sit on a regular 0.75 s clock
pub const TOTAL_BEATS: f32 = 60.0;
pub const TAG: &str = "FILM 1 · MISCONCEPTIONS";

pub struct Sc { pub name: &'static str, pub a: f32, pub b: f32 }
pub fn scenes() -> Vec<Sc> {
    let v = [("Hook", 0.0, 2.0), ("DoubleTime", 2.0, 6.0), ("SpringEnergy", 6.0, 10.0), ("Frequency", 10.0, 14.0), ("Capacitors", 14.0, 18.0),
        ("Lorentz", 18.0, 26.0), ("MatterWave", 26.0, 30.0), ("Grid", 30.0, 52.0), ("End", 52.0, 60.0)];
    v.iter().map(|(n, a, b)| Sc { name: n, a: a * BEAT, b: b * BEAT }).collect()
}
pub fn total() -> f32 { TOTAL_BEATS * BEAT }

/// (id, short label, right-hand side, wrong-hand side) computed from each exercise's `wrongCode`.
pub const PAIRS: [(&str, &str, &str, &str); 12] = [
    ("equalDisplacement", "Equal intervals", "3", "1"),
    ("doubleTime", "Double the time", "2", "1"),
    ("opposingForces", "Opposing forces", "2", "4"),
    ("internalPair", "Third-law pair", "0", "6"),
    ("netWork", "Work = ΔK", "4", "8"),
    ("springEnergy", "Double the stretch", "4", "2"),
    ("oscillatorEnergy", "Energy at x = A", "1", "0"),
    ("oscillatorFrequency", "4× stiffness", "2", "4"),
    ("seriesCapacitors", "Capacitors in series", "1", "4"),
    ("lorentzInterval", "Lorentz boost", "25", "16"),
    ("properTimeSquare", "Proper time", "3", "5"),
    ("matterWave", "Doubling momentum", "2", "8"),
];

pub fn draw(t: f32) -> S {
    let sc = scenes();
    let idx = sc.iter().rposition(|s| t >= s.a).unwrap_or(0);
    let s = &sc[idx];
    let lt = t - s.a; let dur = s.b - s.a;
    let body = match s.name {
        "Hook" => hook(lt),
        "DoubleTime" => double_time(lt),
        "SpringEnergy" => spring(lt),
        "Frequency" => freq(lt),
        "Capacitors" => caps(lt),
        "Lorentz" => lorentz(lt),
        "MatterWave" => wave(lt),
        "Grid" => grid(lt),
        _ => end(lt),
    };
    let out = 1.0 - io(prog(lt, dur - 0.1, dur)) * 0.0;
    fframes::svgr!(<g>{bg(t, total())}<g opacity={out}>{body}</g>{chrome(TAG, t)}</g>)
}

fn hook(t: f32) -> S {
    // A cart speeds up from rest: x = ½·a·t². The question lands before the second beat.
    let a = 360.0;
    let x = |u: f32| 220.0 + 0.5 * a * u * u * 0.9;
    let mut kids: Vec<S> = vec![line(160.0, 790.0, 1760.0, 790.0, EDGE, 4.0, 1.0)];
    for i in 0..8 {
        let u = i as f32 * 0.17;
        if u < t { kids.push(circ(x(u), 790.0, 8.0, COPPER_HI, "none", 0.0, 0.7)); }
    }
    let cx = x(t.min(1.4));
    kids.push(rect(cx - 60.0, 730.0, 120.0, 52.0, 10.0, IVORY, 1.0));
    kids.push(circ(cx - 30.0, 792.0, 14.0, NAVY0, IVORY, 5.0, 1.0));
    kids.push(circ(cx + 30.0, 792.0, 14.0, NAVY0, IVORY, 5.0, 1.0));
    let k = en(t, 0.0, 0.35); let k2 = en(t, 0.45, 0.35); let k3 = en(t, 0.95, 0.3);
    fframes::svgr!(<g>{kids}
        {txr(960.0, 330.0, 150.0, XB, IVORY, "middle", k, 40.0, "Double the time.")}
        {txr(960.0, 450.0, 72.0, SEMI, MUTED, "middle", k2, 30.0, "x = ½ · a · t²")}
        {txr(960.0, 600.0, 120.0, XB, COPPER_HI, "middle", k3, 30.0, "2× ?")}
    </g>)
}

fn bars_scene(t: f32, head1: &str, sub: &str, unit_lbl: &str, wrong_lbl: &str, right_lbl: &str, wrong_h: f32, right_h: f32, line1: &str, line2: &str, refute: &str) -> S {
    let base = 930.0; let u = 150.0;
    let kb = en(t, 0.25, 0.5);
    let kr = en(t, 0.6, 0.7);
    let kw = en(t, 1.1, 0.4);
    let kx = prog(t, 1.5, 1.8);
    let kt = prog(t, 1.9, 2.3);
    let mut kids: Vec<S> = vec![line(300.0, base, 1060.0, base, EDGE, 4.0, 1.0)];
    kids.push(rect(380.0, base - u * kb, 150.0, u * kb, 8.0, MUTED, 1.0));
    kids.push(tx(455.0, base + 52.0, 36.0, SEMI, MUTED, "middle", kb, unit_lbl));
    // ghost wrong bar (dashed), crossed out
    let gh = u * wrong_h * kw;
    kids.push(fframes::svgr!(<rect x="620" y={base - gh} width="150" height={gh.max(0.01)} rx="8" fill="none" stroke={COPPER_HI} stroke-width="5" stroke-dasharray="16 10" opacity={kw}/>));
    kids.push(tx(695.0, base + 52.0, 36.0, SEMI, COPPER_HI, "middle", kw, wrong_lbl));
    kids.push(cross(695.0, base - gh - 46.0, 22.0, COPPER_HI, kx));
    // right bar
    let rh = u * right_h * kr;
    kids.push(rect(860.0, base - rh, 150.0, rh.max(0.01), 8.0, GREEN, 1.0));
    kids.push(tx(935.0, base + 52.0, 36.0, SEMI, GREEN, "middle", kr, right_lbl));
    kids.push(tick(935.0, base - rh - 46.0, 22.0, GREEN, kt));
    fframes::svgr!(<g>{head(t, 0.0, head1, sub)}{kids}
        {g(en(t, 1.0, 0.5), 30.0, vec![card(1180.0, 400.0, 620.0, 360.0, 1.0),
            tx(1220.0, 470.0, 34.0, SEMI, MUTED, "start", 1.0, "Lean 4"),
            tx(1220.0, 550.0, 40.0, REG, IVORY, "start", 1.0, line1),
            tx(1220.0, 620.0, 40.0, SEMI, GREEN, "start", prog(t, 1.9, 2.2), line2),
            tx(1220.0, 700.0, 34.0, REG, COPPER_HI, "start", prog(t, 1.6, 1.9), refute)])}
    </g>)
}

fn double_time(t: f32) -> S {
    bars_scene(t, "Double the time", "A cart from rest: how far does it go?", "t", "2× ✗", "4×", 2.0, 4.0 / 1.0 * 1.0, "a·(2t)²/2 = 4·(a·t²/2)", "proved  ✓", "wrong claim: 2 = 1  refuted")
}

fn spring(t: f32) -> S {
    // U = k x²/2: points at x and 2x on the parabola, same pair pattern.
    let ox = 260.0; let oy = 900.0; let sx = 300.0; let sy = 120.0;
    let curve_k = prog(t, 0.1, 1.0);
    let mut pts = Vec::new();
    let n = (40.0 * curve_k) as i32;
    for i in 0..=n { let x = i as f32 / 40.0 * 2.2; pts.push((ox + x * sx, oy - 0.5 * 2.0 * x * x * 1.0 * sy * 0.5 * 2.0)); }
    // U(x) = x²/2 * 2 (k=2): U(1)=1, U(2)=4
    let u1 = oy - 1.0 * sy; let u2 = oy - 4.0 * sy;
    let k1 = en(t, 0.8, 0.4); let k2 = en(t, 1.3, 0.5); let kw = en(t, 1.5, 0.4);
    let kids: Vec<S> = vec![line(ox - 20.0, oy, ox + 2.3 * sx, oy, EDGE, 4.0, 1.0), line(ox, oy + 20.0, ox, oy - 4.4 * sy, EDGE, 4.0, 1.0),
        pline(&pts, MUTED, 6.0, 1.0),
        dline(ox + sx, oy, ox + sx, u1, MUTED, 3.0, k1), circ(ox + sx, u1, 14.0, IVORY, "none", 0.0, k1),
        dline(ox + 2.0 * sx, oy, ox + 2.0 * sx, u2, GREEN, 3.0, k2), circ(ox + 2.0 * sx, u2, 16.0, GREEN, "none", 0.0, k2),
        circ(ox + 2.0 * sx, oy - 2.0 * sy, 14.0, "none", COPPER_HI, 5.0, kw),
        cross(ox + 2.0 * sx + 60.0, oy - 2.0 * sy, 18.0, COPPER_HI, prog(t, 1.9, 2.3)),
        tx(ox + sx, oy + 56.0, 34.0, SEMI, MUTED, "middle", k1, "x"), tx(ox + 2.0 * sx, oy + 56.0, 34.0, SEMI, GREEN, "middle", k2, "2x"),
        tx(ox - 30.0, oy - 4.0 * sy, 36.0, SEMI, MUTED, "end", k1, "U")];
    fframes::svgr!(<g>{head(t, 0.0, "Double the stretch", "A spring's stored energy: U = kx²/2")}{kids}
        {g(en(t, 1.0, 0.5), 30.0, vec![card(1180.0, 400.0, 620.0, 360.0, 1.0),
            tx(1220.0, 470.0, 34.0, SEMI, MUTED, "start", 1.0, "Lean 4"),
            tx(1220.0, 550.0, 40.0, REG, IVORY, "start", 1.0, "k·(2x)²/2 = 4·(k·x²/2)"),
            tx(1220.0, 620.0, 40.0, SEMI, GREEN, "start", prog(t, 1.9, 2.2), "proved  ✓"),
            tx(1220.0, 700.0, 34.0, REG, COPPER_HI, "start", prog(t, 1.6, 1.9), "wrong claim: 4 = 2  refuted")])}
    </g>)
}

fn freq(t: f32) -> S {
    // Same mass, stiffness k vs 4k: sqrt(4)=2, not 4. Two oscillators in real time.
    let mut kids: Vec<S> = Vec::new();
    let rows = [(560.0, 1.0, "k", MUTED), (800.0, 2.0, "4k", GREEN)];
    for (cy, w, lab, col) in rows {
        let ke = en(t, 0.2, 0.5);
        kids.push(line(300.0, cy, 1100.0, cy, EDGE, 3.0, 1.0));
        let mut pts = Vec::new();
        let n = (120.0 * prog(t, 0.2, 1.4)) as i32;
        for i in 0..=n { let u = i as f32 / 120.0 * 2.0; pts.push((300.0 + u * 400.0, cy - 70.0 * (std::f32::consts::TAU * w * u).sin())); }
        kids.push(pline(&pts, col, 6.0, 1.0));
        // the mass rides at the moving front
        let ph = (std::f32::consts::TAU * w * (t * 0.9)).sin();
        kids.push(circ(1200.0, cy - 70.0 * ph, 22.0, col, "none", 0.0, ke));
        kids.push(tx(220.0, cy + 14.0, 44.0, XB, col, "end", ke, lab));
    }
    let k = en(t, 1.2, 0.5);
    fframes::svgr!(<g>{head(t, 0.0, "Four times as stiff", "How much faster does it ring?")}{kids}
        {txr(1500.0, 580.0, 60.0, XB, MUTED, "middle", k, 30.0, "ω = √(k/m)")}
        {txr(1500.0, 700.0, 100.0, XB, GREEN, "middle", en(t, 1.9, 0.4), 30.0, "2×")}
        {txr(1500.0, 790.0, 44.0, SEMI, COPPER_HI, "middle", en(t, 1.6, 0.4), 20.0, "not 4×:  2 = 4 refuted")}
        {cross(1730.0, 735.0, 18.0, COPPER_HI, prog(t, 2.2, 2.6))}
    </g>)
}

fn caps(t: f32) -> S {
    // Two identical capacitors in series: C/2, not C + C. C = 2 in the refutation: 2/2 = 1, not 2+2 = 4.
    let mut kids: Vec<S> = Vec::new();
    for (i, x) in [420.0f32, 780.0].iter().enumerate() {
        let k = en(t, 0.2 + 0.2 * i as f32, 0.5);
        kids.push(line(*x - 120.0, 620.0, *x - 30.0, 620.0, IVORY, 6.0, k));
        kids.push(line(*x - 30.0, 560.0, *x - 30.0, 680.0, IVORY, 8.0, k));
        kids.push(line(*x + 30.0, 560.0, *x + 30.0, 680.0, IVORY, 8.0, k));
        kids.push(line(*x + 30.0, 620.0, *x + 120.0, 620.0, IVORY, 6.0, k));
        kids.push(tx(*x, 760.0, 40.0, SEMI, MUTED, "middle", k, "C"));
    }
    let bw = 560.0; let kbar = en(t, 1.0, 0.6);
    kids.push(rect(300.0, 880.0, bw * 0.5 * kbar, 40.0, 8.0, GREEN, 1.0));
    kids.push(dline(300.0 + bw, 850.0, 300.0 + bw, 950.0, COPPER_HI, 3.0, en(t, 1.4, 0.3)));
    kids.push(tx(300.0 + bw * 0.5 * kbar + 20.0, 912.0, 36.0, SEMI, GREEN, "start", kbar, "C/2"));
    kids.push(tx(300.0 + bw + 20.0, 912.0, 36.0, SEMI, COPPER_HI, "start", en(t, 1.4, 0.3), "C + C ✗"));
    fframes::svgr!(<g>{head(t, 0.0, "Two capacitors in series", "Do the capacitances add?")}{kids}
        {g(en(t, 1.0, 0.5), 30.0, vec![card(1180.0, 400.0, 620.0, 360.0, 1.0),
            tx(1220.0, 470.0, 34.0, SEMI, MUTED, "start", 1.0, "Lean 4"),
            tx(1220.0, 550.0, 40.0, REG, IVORY, "start", 1.0, "C·C/(C+C) = C/2"),
            tx(1220.0, 620.0, 40.0, SEMI, GREEN, "start", prog(t, 1.9, 2.2), "proved  ✓"),
            tx(1220.0, 700.0, 34.0, REG, COPPER_HI, "start", prog(t, 1.6, 1.9), "wrong claim: 1 = 4  refuted")])}
    </g>)
}

fn lorentz(t: f32) -> S {
    // Minkowski diagram: a boost slides the point along t² − x² = 1 (invariant); the wrong rule t² + x² would trace a circle.
    let cx = 640.0; let cy = 760.0; let sc = 230.0;
    let rap = 1.15 * io(prog(t, 0.8, 4.6));
    let (ch, sh) = (rap.cosh(), rap.sinh());
    let mut hyp = Vec::new();
    for i in -30..=30 { let a = i as f32 / 30.0 * 1.3; hyp.push((cx + a.sinh() * sc, cy - a.cosh() * sc)); }
    let mut circle = Vec::new();
    for i in 0..=60 { let a = i as f32 / 60.0 * std::f32::consts::PI; circle.push((cx + a.cos() * sc, cy - a.sin() * sc)); }
    let (px, py) = (cx + sh * sc, cy - ch * sc);
    let kd = en(t, 0.2, 0.5);
    let mut kids: Vec<S> = vec![line(cx - 380.0, cy, cx + 380.0, cy, EDGE, 3.0, kd), line(cx, cy + 30.0, cx, cy - 480.0, EDGE, 3.0, kd),
        line(cx - 330.0, cy + 330.0, cx + 330.0, cy - 330.0, EDGE, 3.0, kd), line(cx + 330.0, cy + 330.0, cx - 330.0, cy - 330.0, EDGE, 3.0, kd),
        pline(&circle, COPPER_HI, 5.0, 0.55 * en(t, 1.0, 0.5)), pline(&hyp, GREEN, 7.0, 1.0)];
    kids.push(line(cx, cy, px, py, IVORY, 4.0, 1.0));
    kids.push(circ(px, py, 16.0, IVORY, "none", 0.0, 1.0));
    kids.push(tx(cx + 380.0, cy + 50.0, 32.0, SEMI, MUTED, "end", kd, "x"));
    kids.push(tx(cx + 24.0, cy - 470.0, 32.0, SEMI, MUTED, "start", kd, "t"));
    let r = en(t, 1.6, 0.5);
    fframes::svgr!(<g>{head(t, 0.0, "Boost, don't stretch", "Spacetime distance stays put when you change frames")}{kids}
        {g(r, 30.0, vec![card(1180.0, 330.0, 620.0, 430.0, 1.0),
            tx(1220.0, 400.0, 34.0, SEMI, MUTED, "start", 1.0, "Lean 4"),
            tx(1220.0, 480.0, 42.0, SEMI, GREEN, "start", 1.0, "Δs² = Δt² − Δx²"),
            tx(1220.0, 546.0, 34.0, REG, IVORY, "start", 1.0, "same on the boosted axes"),
            tx(1220.0, 620.0, 36.0, SEMI, COPPER_HI, "start", en(t, 2.6, 0.4), "skip γ:  16 = 25  refuted"),
            tx(1220.0, 690.0, 36.0, SEMI, COPPER_HI, "start", en(t, 3.4, 0.4), "t² + x²:  3 = 5  refuted")])}
        {txr(960.0, 1000.0, 36.0, REG, MUTED, "middle", en(t, 3.8, 0.4), 20.0, "green: the invariant hyperbola · copper: the wrong circle")}
    </g>)
}

fn wave(t: f32) -> S {
    // de Broglie: λ = h/p. Doubling p halves λ.
    let mut kids: Vec<S> = Vec::new();
    let rows = [(560.0, 1.0, "p", MUTED), (800.0, 2.0, "2p", GREEN)];
    for (cy, f, lab, col) in rows {
        let ke = en(t, 0.15, 0.4);
        let mut pts = Vec::new();
        for i in 0..=240 { let u = i as f32 / 240.0 * 3.0; pts.push((300.0 + u * 300.0, cy - 70.0 * (std::f32::consts::TAU * f * (u - t * 0.4)).sin())); }
        kids.push(pline(&pts, col, 6.0, ke));
        kids.push(tx(220.0, cy + 14.0, 44.0, XB, col, "end", ke, lab));
    }
    fframes::svgr!(<g>{head(t, 0.0, "Double the momentum", "What happens to the wavelength?")}{kids}
        {txr(1500.0, 580.0, 60.0, XB, MUTED, "middle", en(t, 0.5, 0.4), 30.0, "λ = h/p")}
        {txr(1500.0, 700.0, 100.0, XB, GREEN, "middle", en(t, 1.1, 0.4), 30.0, "½ λ")}
        {txr(1500.0, 790.0, 44.0, SEMI, COPPER_HI, "middle", en(t, 1.5, 0.4), 20.0, "not 2λ:  2 = 8 refuted")}
    </g>)
}

fn grid(t: f32) -> S {
    // Twelve tiles, one every 1.5 beats; each proof lands green, its wrong twin refuted in copper.
    let mut kids: Vec<S> = Vec::new();
    let dt = 1.5 * BEAT;
    for (i, (id, lab, a, b)) in PAIRS.iter().enumerate() {
        let col = (i % 4) as f32; let row = (i / 4) as f32;
        let x = 120.0 + col * 440.0; let y = 330.0 + row * 220.0;
        let k = en(t, 0.3 + i as f32 * dt, 0.45);
        let kt = prog(t, 0.3 + i as f32 * dt + 0.3, 0.3 + i as f32 * dt + 0.7);
        let no = format!("{:02}", i + 1);
        let rel = if id == &"lorentzInterval" { format!("{} ≠ {}", a, b) } else { format!("{} ≠ {}", a, b) };
        kids.push(g(k, 24.0, vec![card(x, y, 400.0, 190.0, 1.0),
            tx(x + 28.0, y + 56.0, 30.0, SEMI, MUTED, "start", 1.0, &no),
            tx(x + 84.0, y + 56.0, 32.0, SEMI, IVORY, "start", 1.0, lab),
            tx(x + 28.0, y + 128.0, 40.0, SEMI, COPPER_HI, "start", 1.0, &rel),
            tick(x + 350.0, y + 128.0, 18.0, GREEN, kt)]));
    }
    let done = ((t - 0.3) / dt).floor().clamp(0.0, 12.0) as i32;
    fframes::svgr!(<g>{head(t, 0.0, "12 proofs. 12 wrong answers.", "Each wrong twin is refuted by norm_num")}{kids}
        {tx(1800.0, 252.0, 72.0, XB, GREEN, "end", 1.0, &format!("{} / 12", done))}
    </g>)
}

fn end(t: f32) -> S {
    let k = en(t, 0.2, 0.6); let k2 = en(t, 0.9, 0.6); let k3 = en(t, 1.6, 0.6);
    fframes::svgr!(<g>
        {txr(960.0, 420.0, 110.0, XB, IVORY, "middle", k, 40.0, "Try to break every")}
        {txr(960.0, 550.0, 110.0, XB, COPPER_HI, "middle", k, 40.0, "theorem first.")}
        {txr(960.0, 680.0, 40.0, REG, MUTED, "middle", k2, 20.0, "Illinois Physics in Lean · 12 proofs · 12 refuted answers")}
        {txr(960.0, 940.0, 28.0, REG, MUTED, "middle", k3, 10.0, "Music: “Clean Soul” by Kevin MacLeod (incompetech.com), CC BY 4.0 · No voice. Private repository, no public link.")}
    </g>)
}

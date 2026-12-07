//! One lesson per Lean exercise: Predict -> Watch -> Prove -> Break it. 11 s each.
//! `Q` carries the on-screen numbers; data.rs asserts them against paper-data.json.
use crate::kit::*;

pub const LDUR: f32 = 11.0;
const T_PRED: f32 = 0.5;
const T_WATCH: f32 = 3.4;
const T_PROVE: f32 = 7.2;
const T_BREAK: f32 = 9.1;

pub struct Q {
    pub id: &'static str,
    pub title: &'static str,
    pub q: &'static str,
    pub cap: &'static str,
    pub prove: &'static str,
    pub mis: &'static str,
    /// (true value, wrong value) shown in the Break-it step
    pub right: &'static str,
    pub wrong: &'static str,
}

pub const QS: [Q; 12] = [
    Q { id: "equalDisplacement", title: "Equal steps", q: "A cart rolls at steady speed. Does equal time give equal distance?", cap: "Steady speed: equal gaps. Speeding up: the gaps keep growing.", prove: "x(t+2dt) − x(t+dt) = x(t+dt) − x(t)", mis: "Mistake: equal time is enough.", right: "3", wrong: "1" },
    Q { id: "doubleTime", title: "Double the time", q: "A cart starts from rest and speeds up steadily. Wait twice as long. How much farther?", cap: "Twice the time, four times the distance.", prove: "a·(2t)²/2 = 4·(a·t²/2)", mis: "Mistake: twice the time, twice the distance.", right: "2", wrong: "1" },
    Q { id: "opposingForces", title: "Tug of war", q: "6 N pushes right, 2 N pushes left, on a 2 kg block. How fast does it speed up?", cap: "Net force is the difference: 6 − 2 = 4 N, not 8.", prove: "m·a = fR − fL   so   a = (fR − fL)/m", mis: "Mistake: add the two forces.", right: "2", wrong: "4" },
    Q { id: "internalPair", title: "Equal and opposite", q: "Two carts push on each other. What do their momentum changes add up to?", cap: "Each cart feels the other's push. The two cancel.", prove: "dpA + dpB = fBA + fAB = 0", mis: "Mistake: count both pushes the same way.", right: "0", wrong: "6" },
    Q { id: "netWork", title: "Work becomes motion", q: "Push a 2 kg block 1 m with a steady force. Where does the work go?", cap: "The work lands in the block's motion: ½mv².", prove: "m·a·Δx = ½mv₁² − ½mv₀²", mis: "Mistake: forget the ½.", right: "4", wrong: "8" },
    Q { id: "springEnergy", title: "Stretch twice as far", q: "Stretch a spring twice as far. How much more energy does it store?", cap: "Twice the stretch stores four times the energy.", prove: "k·(2x)²/2 = 4·(k·x²/2)", mis: "Mistake: twice the stretch, twice the energy.", right: "4", wrong: "2" },
    Q { id: "oscillatorEnergy", title: "Energy at the edge", q: "A mass swings on a spring and stops at the far end. Is its energy zero there?", cap: "Motion energy and spring energy trade places. The total never moves.", prove: "½m(Aω sin θ)² + ½k(A cos θ)² = ½kA²", mis: "Mistake: no energy at the far end.", right: "1", wrong: "0" },
    Q { id: "oscillatorFrequency", title: "A stiffer spring", q: "Make the spring four times stiffer. How much faster does it swing?", cap: "Four times stiffer: twice as fast, not four times.", prove: "m·ω² = k  and  m·ω′² = 4k   so   ω′ = 2ω", mis: "Mistake: four times stiffer, four times faster.", right: "2", wrong: "4" },
    Q { id: "seriesCapacitors", title: "Two in a row", q: "Chain two identical capacitors end to end. What is the total capacitance?", cap: "In a chain, the total capacity drops to half.", prove: "C_eq·(C + C) = C·C   so   C_eq = C/2", mis: "Mistake: capacitances add in series.", right: "1", wrong: "4" },
    Q { id: "lorentzInterval", title: "The interval holds still", q: "Hop to a moving observer. Which quantity refuses to change?", cap: "Slide to the moving observer: the point stays on its curve.", prove: "(γ(t − βx))² − (γ(x − βt))² = t² − x²", mis: "Mistake: leave out the factor γ.", right: "25", wrong: "16" },
    Q { id: "properTimeSquare", title: "A moving clock", q: "A clock rides between two events while moving. Does it count less time?", cap: "The moving clock ticks fewer times: its own time is shorter.", prove: "t² − x² < t²   when x ≠ 0", mis: "Mistake: add the space term.", right: "3", wrong: "5" },
    Q { id: "matterWave", title: "Faster, shorter wave", q: "Double an electron's momentum. What happens to its wavelength?", cap: "Double the momentum, halve the wavelength.", prove: "h/(2p) = (h/p)/2", mis: "Mistake: twice the momentum, twice the wavelength.", right: "2", wrong: "8" },
];

const PX: f32 = 160.0; // panel left
const PY: f32 = 290.0; // panel top

fn lab(x: f32, y: f32, s: &str, col: &str, o: f32) -> S { tx(x, y, 32.0, SEMI, col, "middle", o, s) }
fn labl(x: f32, y: f32, s: &str, col: &str, o: f32) -> S { tx(x, y, 32.0, SEMI, col, "start", o, s) }

fn cart(cx: f32, cy: f32, col: &str, o: f32) -> S {
    fframes::svgr!(<g opacity={o}>
        {rect(cx - 46.0, cy - 40.0, 92.0, 38.0, 9.0, col, 1.0)}
        {circ(cx - 24.0, cy + 2.0, 11.0, VOID, col, 4.0, 1.0)}
        {circ(cx + 24.0, cy + 2.0, 11.0, VOID, col, 4.0, 1.0)}
    </g>)
}


/// Watch-step animation for exercise `i`; u in 0..1 (u = 0 is the setup shown while you predict).
fn watch(i: usize, u: f32) -> S {
    match i {
        0 => w_equal(u), 1 => w_double(u), 2 => w_tug(u), 3 => w_pair(u), 4 => w_work(u), 5 => w_spring(u),
        6 => w_osc(u), 7 => w_freq(u), 8 => w_caps(u), 9 => w_lorentz(u), 10 => w_proper(u), _ => w_wave(u),
    }
}

fn w_equal(u: f32) -> S {
    let (ox, unit) = (300.0, 300.0);
    let t = 2.0 * io(u * 0.0 + u); let mut kids: Vec<S> = Vec::new();
    for (y, name, col, quad) in [(440.0f32, "Steady speed", ICE, false), (650.0, "Speeding up", EMBER, true)] {
        let pos = |t: f32| if quad { t * t } else { t };
        kids.push(line(ox - 60.0, y + 42.0, ox + 4.0 * unit + 60.0, y + 42.0, DIM, 3.0, 1.0));
        kids.push(labl(ox - 60.0, y - 70.0, name, col, 1.0));
        for k in 0..3 {
            let tk = k as f32;
            let x = ox + pos(tk) * unit;
            kids.push(line(x, y + 30.0, x, y + 54.0, col, 3.0, 0.9));
            if t >= tk - 0.02 { kids.push(glowdot(x, y + 42.0, 7.0, col, 1.0)); }
        }
        for k in 0..2 {
            let (a, b) = (pos(k as f32), pos(k as f32 + 1.0));
            let kk = prog(t, k as f32 + 1.0 - 0.1, k as f32 + 1.0 + 0.5);
            let (xa, xb) = (ox + a * unit, ox + lerp(a, b, kk) * unit);
            kids.push(line(xa, y + 82.0, xb, y + 82.0, col, 5.0, kk.min(1.0)));
            kids.push(tx((xa + xb) / 2.0, y + 126.0, 34.0, SEMI, col, "middle", kk, &format!("{}", (b - a) as i32)));
        }
        kids.push(cart(ox + pos(t) * unit, y + 14.0, col, 1.0));
    }
    kids.push(tx(1620.0, 330.0, 34.0, SEMI, MUTED, "end", 1.0, &format!("time  {:.1} s", t)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_double(u: f32) -> S {
    let (ox, unit, y) = (260.0, 330.0, 560.0);
    let t = 2.0 * u; let mut kids: Vec<S> = vec![line(ox - 60.0, y + 42.0, ox + 4.0 * unit + 60.0, y + 42.0, DIM, 3.0, 1.0)];
    for (tk, name, p) in [(1.0f32, "t", 1.0f32), (2.0, "2t", 4.0)] {
        let x = ox + p * unit; let k = prog(t, tk - 0.05, tk + 0.4);
        kids.push(line(x, y + 20.0, x, y + 150.0, ICE, 3.0, k));
        kids.push(tx(x, y + 200.0, 40.0, XB, ICE, "middle", k, &format!("{}× the distance", p as i32)));
        kids.push(tx(x, y + 244.0, 30.0, REG, MUTED, "middle", k, &format!("after {}", name)));
    }
    let kg = prog(u, 0.55, 0.9);
    kids.push(fframes::svgr!(<circle cx={ox + 2.0 * unit} cy={y + 42.0} r="26" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="10 8" opacity={kg}/>));
    kids.push(tx(ox + 2.0 * unit, y - 20.0, 30.0, SEMI, EMBER, "middle", kg, "2× ?"));
    kids.push(cross(ox + 2.0 * unit, y + 42.0, 18.0, EMBER, prog(u, 0.85, 1.0)));
    kids.push(cart(ox + t * t * unit, y + 14.0, AMBER, 1.0));
    kids.push(tx(1620.0, 330.0, 34.0, SEMI, MUTED, "end", 1.0, &format!("time  {:.1}", t)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_tug(u: f32) -> S {
    let tau = 3.0 * u; let x = 640.0 + 40.0 * tau * tau; let y = 560.0;
    let mut kids: Vec<S> = vec![line(300.0, y + 42.0, 1060.0, y + 42.0, DIM, 3.0, 1.0)];
    kids.push(rect(x - 55.0, y - 55.0, 110.0, 95.0, 12.0, IVORY, 1.0));
    kids.push(tx(x, y + 8.0, 34.0, SEMI, VOID, "middle", 1.0, "2 kg"));
    kids.push(arrow(x + 62.0, y - 8.0, x + 62.0 + 6.0 * 24.0, y - 8.0, ICE, 8.0, 1.0));
    kids.push(tx(x + 62.0 + 72.0, y - 36.0, 32.0, SEMI, ICE, "middle", 1.0, "6 N"));
    kids.push(arrow(x - 62.0, y - 8.0, x - 62.0 - 2.0 * 24.0, y - 8.0, EMBER, 8.0, 1.0));
    kids.push(tx(x - 62.0 - 24.0, y - 36.0, 32.0, SEMI, EMBER, "middle", 1.0, "2 N"));
    let kn = en(u, 0.12, 0.2);
    kids.push(arrow(x - 40.0, y - 130.0, x - 40.0 + 4.0 * 24.0, y - 130.0, AMBER, 10.0, kn));
    kids.push(tx(x + 20.0, y - 160.0, 32.0, SEMI, AMBER, "middle", kn, "net  4 N"));
    // speed after 1 s: right bars
    let (bx, base) = (1340.0, 790.0); let kb = en(u, 0.45, 0.35); let kw = en(u, 0.7, 0.3);
    kids.push(tx(bx + 150.0, 340.0, 30.0, SEMI, MUTED, "middle", 1.0, "speed gained each second"));
    kids.push(line(bx - 30.0, base, bx + 330.0, base, DIM, 3.0, 1.0));
    kids.push(rect(bx + 20.0, base - 2.0 * 90.0 * kb, 110.0, 2.0 * 90.0 * kb, 8.0, AMBER, 1.0));
    kids.push(tx(bx + 75.0, base + 44.0, 32.0, SEMI, AMBER, "middle", kb, "2"));
    kids.push(fframes::svgr!(<rect x={bx + 190.0} y={base - 4.0 * 90.0 * kw} width="110" height={(4.0 * 90.0 * kw).max(0.01)} rx="8" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="12 9" opacity={kw}/>));
    kids.push(tx(bx + 245.0, base + 44.0, 32.0, SEMI, EMBER, "middle", kw, "4 ?"));
    kids.push(cross(bx + 245.0, base - 4.0 * 90.0 - 36.0, 18.0, EMBER, prog(u, 0.9, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_pair(u: f32) -> S {
    let e = eo(prog(u, 0.05, 0.8)); let y = 560.0; let cx = 620.0;
    let (xa, xb) = (cx - 60.0 - 130.0 * e, cx + 60.0 + 130.0 * e);
    let mut kids: Vec<S> = vec![line(260.0, y + 42.0, 1000.0, y + 42.0, DIM, 3.0, 1.0)];
    kids.push(cart(xa, y + 14.0, ICE, 1.0)); kids.push(cart(xb, y + 14.0, AMBER, 1.0));
    kids.push(tx(xa, y - 110.0, 34.0, SEMI, ICE, "middle", 1.0, "A"));
    kids.push(tx(xb, y - 110.0, 34.0, SEMI, AMBER, "middle", 1.0, "B"));
    let k = en(u, 0.1, 0.25);
    kids.push(arrow(xa - 52.0, y - 20.0, xa - 52.0 - 100.0 * k, y - 20.0, ICE, 8.0, k));
    kids.push(arrow(xb + 52.0, y - 20.0, xb + 52.0 + 100.0 * k, y - 20.0, AMBER, 8.0, k));
    // momentum-rate bars
    let (bx, base) = (1240.0, 560.0); let kb = en(u, 0.4, 0.3); let ks = en(u, 0.65, 0.25); let kw = en(u, 0.8, 0.2);
    kids.push(tx(bx + 160.0, 340.0, 30.0, SEMI, MUTED, "middle", 1.0, "momentum change per second"));
    kids.push(line(bx - 20.0, base, bx + 340.0, base, DIM, 3.0, 1.0));
    kids.push(rect(bx + 10.0, base, 90.0, 3.0 * 55.0 * kb, 8.0, ICE, 1.0));
    kids.push(rect(bx + 130.0, base - 3.0 * 55.0 * kb, 90.0, 3.0 * 55.0 * kb, 8.0, AMBER, 1.0));
    kids.push(tx(bx + 55.0, base + 3.0 * 55.0 * kb + 40.0, 32.0, SEMI, ICE, "middle", kb, "−3"));
    kids.push(tx(bx + 175.0, base - 3.0 * 55.0 * kb - 16.0, 32.0, SEMI, AMBER, "middle", kb, "+3"));
    kids.push(tx(bx + 160.0, 760.0, 44.0, XB, IVORY, "middle", ks, "sum = 0"));
    kids.push(tx(bx + 160.0, 810.0, 30.0, REG, EMBER, "middle", kw * 0.9, "(counting both the same way gives 6)"));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_work(u: f32) -> S {
    let e = io(prog(u, 0.05, 0.75)); let y = 580.0; let x = 300.0 + 420.0 * e;
    let mut kids: Vec<S> = vec![line(240.0, y + 42.0, 800.0, y + 42.0, DIM, 3.0, 1.0)];
    kids.push(dline(720.0, y - 70.0, 720.0, y + 60.0, MUTED, 3.0, 1.0));
    kids.push(tx(510.0, y + 120.0, 30.0, SEMI, MUTED, "middle", 1.0, "pushed 1 m"));
    kids.push(rect(x - 55.0, y - 55.0, 110.0, 95.0, 12.0, IVORY, 1.0));
    kids.push(tx(x, y + 8.0, 32.0, SEMI, VOID, "middle", 1.0, "2 kg"));
    kids.push(arrow(x - 130.0, y - 8.0, x - 62.0, y - 8.0, AMBER, 9.0, 1.0));
    let (bx, base) = (1050.0, 790.0); let kw = en(u, 0.5, 0.3);
    kids.push(tx(bx + 280.0, 340.0, 30.0, SEMI, MUTED, "middle", 1.0, "energy of motion  ½mv²"));
    kids.push(line(bx - 20.0, base, bx + 600.0, base, DIM, 3.0, 1.0));
    kids.push(rect(bx + 40.0, base - 4.0 * 55.0 * e, 150.0, 4.0 * 55.0 * e, 8.0, AMBER, 1.0));
    kids.push(tx(bx + 115.0, base - 4.0 * 55.0 * e - 20.0, 36.0, XB, AMBER, "middle", e, &format!("{:.0}", 4.0 * e)));
    kids.push(tx(bx + 115.0, base + 44.0, 30.0, REG, MUTED, "middle", 1.0, "work done"));
    kids.push(fframes::svgr!(<rect x={bx + 300.0} y={base - 8.0 * 55.0 * kw} width="150" height={(8.0 * 55.0 * kw).max(0.01)} rx="8" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="12 9" opacity={kw}/>));
    kids.push(tx(bx + 375.0, base - 8.0 * 55.0 * kw - 20.0, 36.0, XB, EMBER, "middle", kw, "8 ?"));
    kids.push(tx(bx + 375.0, base + 44.0, 30.0, REG, EMBER, "middle", kw, "no ½"));
    kids.push(cross(bx + 375.0, base - 8.0 * 55.0 - 70.0, 18.0, EMBER, prog(u, 0.9, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_spring(u: f32) -> S {
    let (ox, oy, sx, sy) = (300.0, 790.0, 330.0, 100.0);
    let cu = prog(u, 0.0, 0.55); let n = (44.0 * cu) as i32; let mut pts = Vec::new();
    for i in 0..=n { let x = i as f32 / 44.0 * 2.2; pts.push((ox + x * sx, oy - x * x * sy)); }
    let k1 = en(u, 0.3, 0.25); let k2 = en(u, 0.55, 0.3); let kw = en(u, 0.75, 0.2);
    let mut kids: Vec<S> = vec![line(ox - 20.0, oy, ox + 2.4 * sx, oy, DIM, 3.0, 1.0), line(ox, oy + 20.0, ox, oy - 4.9 * sy, DIM, 3.0, 1.0), pline(&pts, MUTED, 6.0, 1.0)];
    kids.push(dline(ox + sx, oy, ox + sx, oy - sy, ICE, 3.0, k1)); kids.push(glowdot(ox + sx, oy - sy, 12.0, ICE, k1));
    kids.push(dline(ox + 2.0 * sx, oy, ox + 2.0 * sx, oy - 4.0 * sy, AMBER, 3.0, k2)); kids.push(glowdot(ox + 2.0 * sx, oy - 4.0 * sy, 14.0, AMBER, k2));
    kids.push(tx(ox + sx, oy + 50.0, 32.0, SEMI, ICE, "middle", k1, "x"));
    kids.push(tx(ox + 2.0 * sx, oy + 50.0, 32.0, SEMI, AMBER, "middle", k2, "2x"));
    kids.push(tx(ox + sx + 40.0, oy - sy - 20.0, 34.0, SEMI, ICE, "start", k1, "1 unit"));
    kids.push(tx(ox + 2.0 * sx + 36.0, oy - 4.0 * sy - 10.0, 34.0, SEMI, AMBER, "start", k2, "4 units"));
    kids.push(circ(ox + 2.0 * sx, oy - 2.0 * sy, 15.0, "none", EMBER, 4.0, kw));
    kids.push(tx(ox + 2.0 * sx + 36.0, oy - 2.0 * sy + 10.0, 30.0, SEMI, EMBER, "start", kw, "2 ?"));
    kids.push(cross(ox + 2.0 * sx + 140.0, oy - 2.0 * sy, 16.0, EMBER, prog(u, 0.9, 1.0)));
    kids.push(tx(ox - 30.0, oy - 4.8 * sy, 32.0, SEMI, MUTED, "end", 1.0, "energy"));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_osc(u: f32) -> S {
    let th = std::f32::consts::TAU * u; let (cx, cy, r) = (460.0, 560.0, 190.0);
    let (x, v) = (th.cos(), th.sin());
    let mut kids: Vec<S> = vec![circ(cx, cy, r, "none", DIM, 3.0, 1.0), line(cx - r - 40.0, cy, cx + r + 40.0, cy, DIM, 2.0, 0.6), line(cx, cy - r - 40.0, cx, cy + r + 40.0, DIM, 2.0, 0.6)];
    kids.push(line(cx, cy, cx + r * x, cy - r * v, MUTED, 3.0, 1.0));
    kids.push(dline(cx + r * x, cy - r * v, cx + r * x, cy, ICE, 3.0, 1.0));
    kids.push(glowdot(cx + r * x, cy - r * v, 13.0, AMBER, 1.0));
    kids.push(tx(cx, cy + r + 90.0, 30.0, SEMI, MUTED, "middle", 1.0, "one swing, drawn as a circle"));
    let (bx, base, h) = (980.0, 790.0, 380.0);
    let pe = x * x; let ke = v * v;
    kids.push(line(bx - 30.0, base, bx + 560.0, base, DIM, 3.0, 1.0));
    kids.push(rect(bx, base - h * pe, 140.0, h * pe, 6.0, AMBER, 1.0));
    kids.push(rect(bx, base - h * pe - h * ke, 140.0, h * ke, 6.0, ICE, 1.0));
    kids.push(tx(bx + 170.0, base - h * pe / 2.0 + 10.0, 30.0, SEMI, AMBER, "start", 1.0, "spring"));
    kids.push(tx(bx + 170.0, base - h * pe - h * ke / 2.0 + 10.0, 30.0, SEMI, ICE, "start", 1.0, "motion"));
    kids.push(dline(bx - 20.0, base - h, bx + 420.0, base - h, IVORY, 3.0, 1.0));
    kids.push(tx(bx + 440.0, base - h + 10.0, 32.0, XB, IVORY, "start", 1.0, "total"));
    let kw = prog(u, 0.0, 0.12) * (1.0 - prog(u, 0.2, 0.3)) + prog(u, 0.9, 1.0);
    kids.push(tx(bx + 280.0, base - 24.0, 30.0, SEMI, EMBER, "middle", kw, "wrong claim: total = 0 here"));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_freq(u: f32) -> S {
    let (x0, x1) = (300.0, 1480.0);
    let mut kids: Vec<S> = Vec::new();
    let rows: [(f32, f32, &str, &str, bool, &str); 3] = [(410.0, 2.0, ICE, "soft spring", false, "2 swings"), (570.0, 4.0, AMBER, "4× stiffer", false, "4 swings: twice as fast"), (730.0, 8.0, EMBER, "if it were 4× faster", true, "8 swings ?")];
    for (j, (y, cyc, col, name, ghost, note)) in rows.iter().enumerate() {
        let a = if *ghost { prog(u, 0.55, 0.95) } else { prog(u, 0.0 + 0.12 * j as f32, 0.7 + 0.1 * j as f32) };
        let n = (260.0 * a) as i32; let mut pts = Vec::new();
        for i in 0..=n { let s = i as f32 / 260.0; pts.push((x0 + s * (x1 - x0), y - 52.0 * (std::f32::consts::TAU * cyc * s).sin() * if *ghost { 0.8 } else { 1.0 })); }
        kids.push(if *ghost { dpline(&pts, col, 4.0, 1.0) } else { pline(&pts, col, 5.0, 1.0) });
        kids.push(tx(x0 - 30.0, y + 10.0, 30.0, SEMI, col, "end", 1.0, name));
        kids.push(tx(x1 + 30.0, y + 10.0, 32.0, SEMI, col, "start", prog(a, 0.9, 1.0), note));
    }
    kids.push(cross(x1 + 440.0, 730.0, 16.0, EMBER, prog(u, 0.93, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_caps(u: f32) -> S {
    let mut kids: Vec<S> = Vec::new(); let base = 790.0; let h = 200.0;
    // schematic: two capacitors in a row
    let ks = en(u, 0.0, 0.25);
    kids.push(line(240.0, 400.0, 700.0, 400.0, MUTED, 4.0, ks));
    for cx in [380.0f32, 560.0] {
        kids.push(line(cx - 14.0, 360.0, cx - 14.0, 440.0, IVORY, 6.0, ks)); kids.push(line(cx + 14.0, 360.0, cx + 14.0, 440.0, IVORY, 6.0, ks));
    }
    kids.push(tx(470.0, 330.0, 30.0, SEMI, MUTED, "middle", ks, "two identical, end to end"));
    let k1 = en(u, 0.15, 0.3); let k2 = en(u, 0.45, 0.35); let kw = en(u, 0.75, 0.25);
    kids.push(line(240.0, base, 1660.0, base, DIM, 3.0, 1.0));
    kids.push(rect(300.0, base - h * k1, 130.0, h * k1, 8.0, ICE, 1.0)); kids.push(tx(365.0, base + 44.0, 32.0, SEMI, ICE, "middle", k1, "C"));
    kids.push(rect(460.0, base - h * k1, 130.0, h * k1, 8.0, ICE, 1.0)); kids.push(tx(525.0, base + 44.0, 32.0, SEMI, ICE, "middle", k1, "C"));
    let e = h / 2.0 * k2;
    kids.push(rect(900.0, base - e, 130.0, e, 8.0, AMBER, 1.0)); kids.push(tx(965.0, base + 44.0, 32.0, SEMI, AMBER, "middle", k2, "total = C/2"));
    kids.push(fframes::svgr!(<rect x="1220" y={base - 2.0 * h * kw} width="130" height={(2.0 * h * kw).max(0.01)} rx="8" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="12 9" opacity={kw}/>));
    kids.push(tx(1285.0, base + 44.0, 32.0, SEMI, EMBER, "middle", kw, "C + C ?"));
    kids.push(cross(1285.0, base - 2.0 * h - 40.0, 18.0, EMBER, prog(u, 0.92, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_lorentz(u: f32) -> S {
    let (ox, oy, s) = (520.0, 800.0, 58.0);
    let phi = (0.6f32).atanh() * io(u);
    let mut kids: Vec<S> = vec![line(ox - 260.0, oy, ox + 900.0, oy, DIM, 3.0, 1.0), line(ox, oy + 20.0, ox, oy - 470.0, DIM, 3.0, 1.0)];
    kids.push(dline(ox, oy, ox + 440.0, oy - 440.0, DIM, 2.0, 0.8));
    kids.push(tx(ox + 900.0, oy + 44.0, 30.0, SEMI, MUTED, "end", 1.0, "space"));
    kids.push(tx(ox + 20.0, oy - 450.0, 30.0, SEMI, MUTED, "start", 1.0, "time"));
    let pts: Vec<(f32, f32)> = (-24..=24).map(|i| { let p = i as f32 / 24.0 * 1.15; (ox + 5.0 * p.sinh() * s, oy - 5.0 * p.cosh() * s) }).collect();
    kids.push(pline(&pts, MUTED, 5.0, 1.0));
    let (px, py) = (ox + 5.0 * phi.sinh() * s, oy - 5.0 * phi.cosh() * s);
    kids.push(line(ox, oy, px, py, AMBER, 4.0, 0.8));
    kids.push(glowdot(px, py, 13.0, AMBER, 1.0));
    kids.push(glowdot(ox, oy - 5.0 * s, 10.0, ICE, 1.0));
    kids.push(tx(ox - 24.0, oy - 5.0 * s + 10.0, 30.0, SEMI, ICE, "end", 1.0, "start"));
    kids.push(tx(1040.0, 420.0, 40.0, XB, IVORY, "start", 1.0, "t² − x² = 25"));
    kids.push(tx(1040.0, 470.0, 30.0, REG, MUTED, "start", 1.0, "same for every observer"));
    // wrong point: drop gamma -> (x=3, t=5) lands inside the curve
    let kw = en(u, 0.8, 0.2);
    kids.push(glowdot(ox + 3.0 * s, oy - 5.0 * s, 11.0, EMBER, kw));
    kids.push(tx(ox + 3.0 * s + 28.0, oy - 5.0 * s + 52.0, 30.0, SEMI, EMBER, "start", kw, "5² − 3² = 16 ?"));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_proper(u: f32) -> S {
    let (ox, oy, s) = (560.0, 810.0, 150.0);
    let t = 2.0 * u; let mut kids: Vec<S> = vec![line(ox - 160.0, oy, ox + 560.0, oy, DIM, 3.0, 1.0), line(ox, oy + 20.0, ox, oy - 2.4 * s, DIM, 3.0, 1.0)];
    kids.push(line(ox, oy, ox, oy - 2.0 * s, ICE, 3.0, 0.5));
    kids.push(line(ox, oy, ox + 1.0 * s, oy - 2.0 * s, AMBER, 3.0, 0.5));
    // ticks every 1/2 of own time
    for k in 1..=4 { let ty = 0.5 * k as f32; if t >= ty { kids.push(line(ox - 18.0, oy - ty * s, ox + 18.0, oy - ty * s, ICE, 5.0, 1.0)); } }
    let tpt = 0.5 / (3.0f32.sqrt() / 2.0);
    for k in 1..=3 { let tt = tpt * k as f32; if t >= tt { kids.push(line(ox + tt / 2.0 * s - 18.0, oy - tt * s - 10.0, ox + tt / 2.0 * s + 18.0, oy - tt * s + 10.0, AMBER, 5.0, 1.0)); } }
    kids.push(glowdot(ox, oy - t * s, 12.0, ICE, 1.0)); kids.push(glowdot(ox + t / 2.0 * s, oy - t * s, 12.0, AMBER, 1.0));
    kids.push(tx(ox - 30.0, oy - 2.0 * s - 20.0, 30.0, SEMI, ICE, "middle", 1.0, "stays put: 4 ticks"));
    kids.push(tx(ox + s + 40.0, oy - 2.0 * s - 20.0, 30.0, SEMI, AMBER, "start", 1.0, "moves: 3 ticks"));
    let (bx, base) = (1280.0, 790.0); let kb = en(u, 0.5, 0.3); let kw = en(u, 0.8, 0.2);
    kids.push(line(bx - 20.0, base, bx + 420.0, base, DIM, 3.0, 1.0));
    kids.push(rect(bx, base - 4.0 * 62.0 * kb, 100.0, 4.0 * 62.0 * kb, 8.0, ICE, 1.0)); kids.push(tx(bx + 50.0, base + 44.0, 30.0, SEMI, ICE, "middle", kb, "t² = 4"));
    kids.push(rect(bx + 140.0, base - 3.0 * 62.0 * kb, 100.0, 3.0 * 62.0 * kb, 8.0, AMBER, 1.0)); kids.push(tx(bx + 190.0, base + 44.0, 30.0, SEMI, AMBER, "middle", kb, "own² = 3"));
    kids.push(fframes::svgr!(<rect x={bx + 280.0} y={base - 5.0 * 62.0 * kw} width="100" height={(5.0 * 62.0 * kw).max(0.01)} rx="8" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="12 9" opacity={kw}/>));
    kids.push(tx(bx + 330.0, base + 44.0, 30.0, SEMI, EMBER, "middle", kw, "5 ?"));
    kids.push(cross(bx + 330.0, base - 5.0 * 62.0 - 36.0, 16.0, EMBER, prog(u, 0.92, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

fn w_wave(u: f32) -> S {
    let (x0, x1, y) = (260.0, 1660.0, 520.0);
    let lam = 4.0 - 2.0 * io(prog(u, 0.25, 0.7)); let unit = 175.0;
    let mut pts = Vec::new();
    for i in 0..=320 { let s = i as f32 / 320.0 * 8.0; pts.push((x0 + s * unit * 1.0, y - 70.0 * (std::f32::consts::TAU * s / lam).sin())); }
    let mut kids: Vec<S> = vec![line(x0, y, x1, y, DIM, 2.0, 0.6), pline(&pts, ICE, 6.0, 1.0)];
    kids.push(tx(x0, y - 130.0, 36.0, SEMI, ICE, "start", 1.0, &format!("wavelength  {:.1}", lam)));
    let kp = en(u, 0.2, 0.2);
    kids.push(arrow(x1 - 140.0, y - 140.0, x1 - 20.0, y - 140.0, AMBER, 8.0, kp));
    kids.push(tx(x1 - 80.0, y - 170.0, 32.0, SEMI, AMBER, "middle", kp, if u < 0.25 { "momentum p" } else { "momentum 2p" }));
    let gp: Vec<(f32, f32)> = (0..=320).map(|i| { let s = i as f32 / 320.0 * 8.0; (x0 + s * unit, 740.0 - 56.0 * (std::f32::consts::TAU * s / 8.0).sin()) }).collect();
    let kw = prog(u, 0.7, 0.95);
    let n = (gp.len() as f32 * kw) as usize;
    kids.push(dpline(&gp[..n.max(0).min(gp.len())], EMBER, 4.0, 1.0));
    kids.push(tx(x0 - 20.0, 760.0, 30.0, SEMI, EMBER, "start", kw, "if it doubled: 8 ?"));
    kids.push(cross(x1 + 20.0, 740.0, 16.0, EMBER, prog(u, 0.93, 1.0)));
    fframes::svgr!(<g>{kids}</g>)
}

pub const STAGES: [&str; 4] = ["PREDICT", "WATCH", "PROVE", "BREAK IT"];

/// A full lesson at local time lt (0..LDUR). `idx` is the exercise index 0..12.
pub fn draw(lt: f32, idx: usize) -> S {
    let q = &QS[idx];
    let stage = if lt < T_WATCH { 0 } else if lt < T_PROVE { 1 } else if lt < T_BREAK { 2 } else { 3 };
    let u = prog(lt, T_WATCH, T_PROVE - 0.4);
    let panel_o = if stage >= 2 { 0.38 + 0.62 * (1.0 - io(prog(lt, T_PROVE, T_PROVE + 0.5))) } else { 1.0 };
    let panel_o = if stage == 3 { panel_o.max(0.38) } else { panel_o };
    let mut kids: Vec<S> = Vec::new();
    // ripple from the question's origin
    kids.push(ripples(960.0, 560.0, lt, 0.0, 3, 760.0, AMBER, 0.55));
    let kq = en(lt, 0.15, 0.6);
    kids.push(txr(PX, 110.0, 28.0, SEMI, AMBER, "start", kq, 20.0, &format!("QUESTION {:02}  ·  {}", idx + 1, q.title.to_uppercase())));
    kids.push(txr(PX, 190.0, 40.0, REG, IVORY, "start", en(lt, 0.3, 0.6), 30.0, q.q));
    // panel
    kids.push(fframes::svgr!(<g opacity={panel_o * en(lt, 0.5, 0.6)}>{watch(idx, u)}</g>));
    // predict ring timer
    if stage == 0 {
        let kp = en(lt, 0.9, 0.4) * (1.0 - prog(lt, T_WATCH - 0.35, T_WATCH));
        let a = prog(lt, 1.0, T_WATCH - 0.4);
        let r = 44.0; let circ_len = std::f32::consts::TAU * r;
        kids.push(fframes::svgr!(<g opacity={kp}>
            <circle cx="1700" cy="360" r={r} fill="none" stroke={DIM.to_owned()} stroke-width="5"/>
            <circle cx="1700" cy="360" r={r} fill="none" stroke={AMBER.to_owned()} stroke-width="5" stroke-linecap="round" stroke-dasharray={format!("{} {}", circ_len * a, circ_len)} transform="rotate(-90 1700 360)"/>
        </g>));
        kids.push(tx(1700.0, 450.0, 28.0, SEMI, AMBER, "middle", kp, "your guess"));
    }
    // caption band
    let cap_y = 905.0;
    let c0 = en(lt, 1.0, 0.5) * (1.0 - prog(lt, T_WATCH - 0.3, T_WATCH));
    kids.push(txr(PX, cap_y, 44.0, SEMI, IVORY, "start", c0, 20.0, "Pause. Say your answer out loud before it plays."));
    let c1 = en(lt, T_WATCH + 0.2, 0.5) * (1.0 - prog(lt, T_PROVE - 0.3, T_PROVE));
    kids.push(txr(PX, cap_y, 44.0, SEMI, IVORY, "start", c1, 20.0, q.cap));
    let c2 = en(lt, T_PROVE + 0.1, 0.5) * (1.0 - prog(lt, T_BREAK - 0.3, T_BREAK));
    kids.push(fframes::svgr!(<g>
        {txr(PX, cap_y - 56.0, 28.0, SEMI, MUTED, "start", c2, 14.0, "LEAN CHECKS EVERY STEP")}
        {txr(PX, cap_y + 8.0, 46.0, SEMI, AMBER, "start", c2, 20.0, q.prove)}
        {tick(1790.0, cap_y - 12.0, 26.0, ICE, prog(lt, T_PROVE + 0.9, T_PROVE + 1.4))}
    </g>));
    let c3 = en(lt, T_BREAK + 0.1, 0.5);
    let claim = format!("{}  Wrong answer {}  ·  truth {}", q.mis, q.wrong, q.right);
    kids.push(fframes::svgr!(<g>
        {txr(PX, cap_y - 56.0, 28.0, SEMI, MUTED, "start", c3, 14.0, "NOW BREAK IT")}
        {txr(PX, cap_y + 8.0, 42.0, SEMI, EMBER, "start", c3, 20.0, &claim)}
        {cross(1790.0, cap_y - 12.0, 20.0, EMBER, prog(lt, T_BREAK + 0.7, T_BREAK + 1.1))}
        {txr(PX, cap_y + 62.0, 30.0, REG, MUTED, "start", prog(lt, T_BREAK + 1.0, T_BREAK + 1.4), 10.0, "Lean refutes it. Wrong answers break loudly.")}
    </g>));
    // stage strip
    let mut strip: Vec<S> = Vec::new();
    for (j, name) in STAGES.iter().enumerate() {
        let x = PX + j as f32 * 260.0;
        let on = if j == stage { 1.0 } else { 0.0 };
        strip.push(circ(x + 8.0, 1030.0, 7.0, if j <= stage { AMBER } else { DIM }, "none", 0.0, 1.0));
        strip.push(tx(x + 28.0, 1040.0, 28.0, SEMI, if j == stage { IVORY } else { DIM }, "start", 1.0, name));
        let _ = on;
    }
    kids.push(fframes::svgr!(<g>{strip}</g>));
    fframes::svgr!(<g>{kids}</g>)
}

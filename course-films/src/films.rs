//! The five films: scene lists and the non-lesson scenes (intros, method, map, Gödel, Physlib, outros).
use crate::kit::*;
use crate::lessons::{self, LDUR, QS};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Intro, Lesson(usize), Outro, PHook, PMethod, PMap, PUse, PEnd, BHook, BGodel, BPhyslib(usize), BEnd }
pub struct Sc { pub name: &'static str, pub a: f32, pub b: f32, pub kind: Kind }

pub const IDS: [&str; 5] = ["path", "ch1", "ch2", "ch3", "break"];
pub const TAGS: [&str; 5] = ["THE PHYSICS PATH", "CHAPTER 1 · MOTION & FORCE", "CHAPTER 2 · ENERGY & OSCILLATION", "CHAPTER 3 · FIELDS, LIGHT & QUANTA", "CHAPTER 4 · WHERE PROOFS BREAK"];

pub const CHAPTERS: [(&str, &str, [usize; 4]); 3] = [
    ("Motion & force", "Four questions about carts, pushes and pairs.", [0, 1, 2, 3]),
    ("Energy & oscillation", "Work, springs and things that swing.", [4, 5, 6, 7]),
    ("Fields, light & quanta", "Capacitors, boosts, clocks and waves.", [8, 9, 10, 11]),
];

fn chain(v: &[(&'static str, f32, Kind)]) -> Vec<Sc> {
    let mut t = 0.0; let mut out = Vec::new();
    for (n, d, k) in v { out.push(Sc { name: n, a: t, b: t + d, kind: *k }); t += d; }
    out
}
pub fn scenes(film: usize) -> Vec<Sc> {
    match film {
        0 => chain(&[("Hook", 6.0, Kind::PHook), ("Method", 24.0, Kind::PMethod), ("Map", 14.0, Kind::PMap), ("Use", 10.0, Kind::PUse), ("End", 5.0, Kind::PEnd)]),
        4 => chain(&[("Hook", 5.0, Kind::BHook), ("Godel", 26.0, Kind::BGodel), ("Higgs", 8.0, Kind::BPhyslib(0)), ("Capacity", 8.0, Kind::BPhyslib(1)), ("Mass", 8.0, Kind::BPhyslib(2)), ("End", 5.0, Kind::BEnd)]),
        c => {
            let q = CHAPTERS[c - 1].2;
            chain(&[("Intro", 6.0, Kind::Intro), ("L1", LDUR, Kind::Lesson(q[0])), ("L2", LDUR, Kind::Lesson(q[1])), ("L3", LDUR, Kind::Lesson(q[2])), ("L4", LDUR, Kind::Lesson(q[3])), ("Outro", 6.0, Kind::Outro)])
        }
    }
}
pub fn total(film: usize) -> f32 { scenes(film).last().map(|s| s.b).unwrap_or(1.0) }

pub fn draw(film: usize, t: f32) -> S {
    static CACHE: LazyLock<Vec<Vec<Sc>>> = LazyLock::new(|| (0..5).map(scenes).collect());
    let sc = &CACHE[film];
    let tot = sc.last().unwrap().b;
    let s = sc.iter().rposition(|s| t >= s.a).unwrap_or(0).min(sc.len() - 1);
    let s = &sc[s];
    let lt = t - s.a; let dur = s.b - s.a;
    let body = match s.kind {
        Kind::Intro => intro(film, lt),
        Kind::Lesson(i) => lessons::draw(lt, i),
        Kind::Outro => outro(film, lt),
        Kind::PHook => p_hook(lt), Kind::PMethod => p_method(lt), Kind::PMap => p_map(lt), Kind::PUse => p_use(lt), Kind::PEnd => p_end(lt),
        Kind::BHook => b_hook(lt), Kind::BGodel => b_godel(lt), Kind::BPhyslib(i) => b_physlib(lt, i), Kind::BEnd => b_end(lt),
    };
    let chrome = fframes::svgr!(<g opacity={en(t, 0.3, 0.8)}>
        {tx(80.0, 66.0, 28.0, SEMI, MUTED, "start", 1.0, TAGS[film])}
        {tx(1840.0, 66.0, 28.0, SEMI, DIM, "end", 1.0, "Illinois Physics in Lean · private preview")}
    </g>);
    let sk = match s.kind { Kind::Lesson(_) => 1.0, _ => scene_k(lt, dur) };
    let fade = if matches!(s.kind, Kind::Lesson(_)) { en(lt, 0.0, 0.3) * (1.0 - io(prog(lt, dur - 0.3, dur))) } else { sk };
    fframes::svgr!(<g>{bg(t, tot, film as u32 + 3)}<g opacity={fade}>{body}</g>{chrome}</g>)
}

fn intro(film: usize, t: f32) -> S {
    let (name, sub, _) = CHAPTERS[film - 1];
    let k = en(t, 0.5, 0.9);
    fframes::svgr!(<g>
        {hole(1450.0, 520.0, 96.0 * (0.85 + 0.15 * en(t, 0.0, 1.5)), t, en(t, 0.0, 1.2))}
        {ripples(1450.0, 520.0, t, 0.8, 5, 560.0, AMBER, 0.6)}
        {txr(140.0, 400.0, 30.0, SEMI, AMBER, "start", en(t, 0.3, 0.6), 20.0, &format!("CHAPTER {}", film))}
        {txr(140.0, 510.0, 104.0, XB, IVORY, "start", k, 40.0, name)}
        {txr(140.0, 590.0, 40.0, REG, MUTED, "start", en(t, 1.1, 0.7), 24.0, sub)}
        {txr(140.0, 760.0, 36.0, SEMI, IVORY, "start", en(t, 2.4, 0.7), 20.0, "For each question:  Predict  ·  Watch  ·  Prove  ·  Break it")}
    </g>)
}

fn outro(film: usize, t: f32) -> S {
    let (_, _, qs) = CHAPTERS[film - 1];
    let mut kids: Vec<S> = vec![txr(140.0, 200.0, 72.0, XB, IVORY, "start", en(t, 0.2, 0.6), 30.0, "What you can now prove")];
    for (j, &qi) in qs.iter().enumerate() {
        let a = 0.7 + 0.5 * j as f32; let y = 340.0 + 120.0 * j as f32;
        let q = &QS[qi];
        kids.push(txr(220.0, y, 48.0, SEMI, IVORY, "start", en(t, a, 0.5), 18.0, &format!("{:02}  {}", qi + 1, q.title)));
        kids.push(txr(220.0, y + 44.0, 30.0, REG, MUTED, "start", en(t, a + 0.1, 0.5), 12.0, &format!("{} is right, {} is the trap", q.right, q.wrong)));
        kids.push(tick(160.0, y - 14.0, 22.0, ICE, prog(t, a + 0.2, a + 0.7)));
    }
    let nx = match film { 1 => "Next: energy & oscillation", 2 => "Next: fields, light & quanta", _ => "Next: where proofs break" };
    kids.push(txr(1840.0, 960.0, 44.0, SEMI, AMBER, "end", en(t, 3.2, 0.7), 20.0, nx));
    fframes::svgr!(<g>{hole(1560.0, 520.0, 70.0, t, en(t, 0.0, 1.0) * 0.8)}{ripples(1560.0, 520.0, t, 0.5, 4, 420.0, AMBER, 0.4)}{kids}</g>)
}

// ---------- film 0: the path ----------
fn p_hook(t: f32) -> S {
    fframes::svgr!(<g>
        {hole(960.0, 440.0, 150.0 * (0.8 + 0.2 * en(t, 0.0, 2.0)), t, en(t, 0.0, 1.4))}
        {ripples(960.0, 440.0, t, 1.0, 6, 800.0, ICE, 0.55)}
        {txr(960.0, 800.0, 98.0, XB, IVORY, "middle", en(t, 1.2, 0.9), 40.0, "Learn physics by breaking it")}
        {txr(960.0, 880.0, 40.0, REG, MUTED, "middle", en(t, 2.4, 0.8), 24.0, "Twelve questions. Every answer proved in Lean.")}
    </g>)
}

fn p_method(t: f32) -> S {
    let step = ((t / 6.0) as usize).min(3); let lt = t - 6.0 * step as f32;
    let names = ["Predict", "Watch", "Prove", "Break it"];
    let lines = ["Say your answer out loud before anything plays.", "Let the picture play. Does it match your guess?", "Lean checks the reasoning line by line.", "Try the tempting wrong answer. Lean refuses it."];
    let k = en(lt, 0.2, 0.6);
    let mut vis: Vec<S> = Vec::new();
    let (cx, cy) = (1330.0, 540.0);
    match step {
        0 => {
            let a = prog(lt, 0.8, 5.2); let r = 120.0; let l = std::f32::consts::TAU * r;
            vis.push(circ(cx, cy, r, "none", DIM, 6.0, 1.0));
            vis.push(fframes::svgr!(<circle cx={cx} cy={cy} r={r} fill="none" stroke={AMBER.to_owned()} stroke-width="6" stroke-linecap="round" stroke-dasharray={format!("{} {}", l * a, l)} transform={format!("rotate(-90 {} {})", cx, cy)}/>));
            vis.push(tx(cx, cy + 56.0, 160.0, XB, IVORY, "middle", en(lt, 0.4, 0.6), "?"));
            vis.push(ripples(cx, cy, lt, 0.3, 4, 420.0, AMBER, 0.5));
        }
        1 => {
            let u = io(prog(lt, 0.6, 5.0)); let n = (60.0 * u) as i32; let mut pts = Vec::new();
            for i in 0..=n { let x = i as f32 / 60.0 * 2.0; pts.push((cx - 260.0 + x * 260.0, cy + 200.0 - x * x * 100.0)); }
            vis.push(line(cx - 300.0, cy + 200.0, cx + 300.0, cy + 200.0, DIM, 3.0, 1.0));
            vis.push(pline(&pts, ICE, 6.0, 1.0));
            if let Some(&(px, py)) = pts.last() { vis.push(circ(px, py, 40.0, AMBER, "none", 0.0, 0.14)); vis.push(circ(px, py, 14.0, AMBER, "none", 0.0, 1.0)); }
        }
        2 => {
            vis.push(frame(cx - 380.0, cy - 110.0, 760.0, 220.0, 20.0, PANEL, DIM, 2.0, en(lt, 0.3, 0.5)));
            vis.push(tx(cx, cy + 12.0, 48.0, SEMI, AMBER, "middle", en(lt, 0.8, 0.6), "a·(2t)²/2 = 4·(a·t²/2)"));
            vis.push(tick(cx, cy + 74.0, 30.0, ICE, prog(lt, 2.2, 3.0)));
        }
        _ => {
            let kb = en(lt, 0.6, 0.5); let kw = en(lt, 1.6, 0.5);
            vis.push(line(cx - 250.0, cy + 200.0, cx + 250.0, cy + 200.0, DIM, 3.0, 1.0));
            vis.push(rect(cx - 170.0, cy + 200.0 - 360.0 * kb, 130.0, 360.0 * kb, 8.0, ICE, 1.0));
            vis.push(fframes::svgr!(<rect x={cx + 40.0} y={cy + 200.0 - 180.0 * kw} width="130" height={(180.0 * kw).max(0.01)} rx="8" fill="none" stroke={EMBER.to_owned()} stroke-width="4" stroke-dasharray="12 9" opacity={kw}/>));
            vis.push(cross(cx + 105.0, cy + 200.0 - 240.0, 20.0, EMBER, prog(lt, 3.0, 3.6)));
        }
    }
    let mut strip: Vec<S> = Vec::new();
    for (j, nm) in names.iter().enumerate() {
        let x = 140.0 + j as f32 * 270.0;
        strip.push(circ(x + 8.0, 1000.0, 7.0, if j <= step { AMBER } else { DIM }, "none", 0.0, 1.0));
        strip.push(tx(x + 28.0, 1010.0, 28.0, SEMI, if j == step { IVORY } else { DIM }, "start", 1.0, nm));
    }
    fframes::svgr!(<g>
        {txr(140.0, 420.0, 40.0, SEMI, AMBER, "start", k, 20.0, &format!("STEP {}", step + 1))}
        {txr(140.0, 560.0, 140.0, XB, IVORY, "start", k, 40.0, names[step])}
        {txr(140.0, 650.0, 40.0, REG, MUTED, "start", en(lt, 0.45, 0.6), 24.0, lines[step])}
        {vis}{strip}
    </g>)
}

fn p_map(t: f32) -> S {
    let cards: [(&str, String, Vec<String>); 4] = [
        ("FILM 1", "Motion & force".into(), CHAPTERS[0].2.iter().map(|&i| QS[i].title.to_string()).collect()),
        ("FILM 2", "Energy & oscillation".into(), CHAPTERS[1].2.iter().map(|&i| QS[i].title.to_string()).collect()),
        ("FILM 3", "Fields, light & quanta".into(), CHAPTERS[2].2.iter().map(|&i| QS[i].title.to_string()).collect()),
        ("FILM 4", "Where proofs break".into(), vec!["A time-loop universe".into(), "Three library bugs".into()]),
    ];
    let mut kids: Vec<S> = vec![txr(140.0, 190.0, 72.0, XB, IVORY, "start", en(t, 0.2, 0.7), 30.0, "Your route"), txr(140.0, 250.0, 36.0, REG, MUTED, "start", en(t, 0.5, 0.7), 20.0, "Take the films in order. Each is about a minute per question.")];
    for (j, (kick, title, items)) in cards.iter().enumerate() {
        let a = 1.0 + 0.9 * j as f32; let k = en(t, a, 0.7); let x = 100.0 + j as f32 * 440.0;
        kids.push(g(k, 40.0, vec![frame(x, 330.0, 400.0, 560.0, 22.0, PANEL, DIM, 2.0, 1.0), tx(x + 30.0, 392.0, 28.0, SEMI, AMBER, "start", 1.0, kick), tx(x + 30.0, 456.0, 33.0, XB, IVORY, "start", 1.0, title)]));
        for (r, it) in items.iter().enumerate() {
            kids.push(txr(x + 30.0, 560.0 + 80.0 * r as f32, 32.0, REG, MUTED, "start", en(t, a + 0.4 + 0.15 * r as f32, 0.5), 12.0, it));
        }
        if j < 3 { kids.push(line(x + 400.0, 610.0, x + 440.0, 610.0, AMBER, 3.0, k * 0.8)); }
    }
    fframes::svgr!(<g>{ripples(1500.0, 150.0, t, 0.0, 3, 500.0, ICE, 0.3)}{kids}</g>)
}

fn p_use(t: f32) -> S {
    let rows = [("1", "Pause on the ring.", "Say your guess out loud. A wrong guess teaches more than no guess."), ("2", "Watch it play.", "Did the picture match what you said? Notice where it surprised you."), ("3", "Read the Lean line, then the trap.", "The proof is the reason. The wrong answer is the mistake to avoid.")];
    let mut kids: Vec<S> = vec![txr(140.0, 200.0, 72.0, XB, IVORY, "start", en(t, 0.2, 0.7), 30.0, "How to watch these films")];
    for (j, (n, h, s)) in rows.iter().enumerate() {
        let a = 1.0 + 1.5 * j as f32; let y = 400.0 + 190.0 * j as f32; let k = en(t, a, 0.6);
        kids.push(circ(190.0, y - 14.0, 44.0, "none", AMBER, 4.0, k));
        kids.push(tx(190.0, y + 2.0, 44.0, XB, AMBER, "middle", k, n));
        kids.push(txr(280.0, y, 56.0, XB, IVORY, "start", k, 20.0, h));
        kids.push(txr(280.0, y + 56.0, 34.0, REG, MUTED, "start", en(t, a + 0.2, 0.6), 14.0, s));
    }
    fframes::svgr!(<g>{hole(1600.0, 300.0, 54.0, t, en(t, 0.0, 1.0) * 0.7)}{kids}</g>)
}

fn p_end(t: f32) -> S {
    fframes::svgr!(<g>
        {hole(960.0, 420.0, 120.0, t, en(t, 0.0, 1.0))}{ripples(960.0, 420.0, t, 0.2, 4, 700.0, AMBER, 0.5)}
        {txr(960.0, 760.0, 84.0, XB, IVORY, "middle", en(t, 0.6, 0.8), 30.0, "Start with chapter 1")}
        {txr(960.0, 830.0, 38.0, REG, MUTED, "middle", en(t, 1.2, 0.8), 20.0, "Motion & force. Predict first.")}
    </g>)
}

// ---------- film 4: where proofs break ----------
fn b_hook(t: f32) -> S {
    fframes::svgr!(<g>
        {hole(960.0, 430.0, 130.0, t, en(t, 0.0, 1.2))}{ripples(960.0, 430.0, t, 0.8, 4, 700.0, EMBER, 0.5)}
        {txr(960.0, 780.0, 96.0, XB, IVORY, "middle", en(t, 1.0, 0.8), 40.0, "A proof is only as good")}
        {txr(960.0, 880.0, 96.0, XB, AMBER, "middle", en(t, 1.5, 0.8), 40.0, "as its setup")}
    </g>)
}

fn b_godel(t: f32) -> S {
    let gs = &crate::data::D["godelLab"]["summary"];
    let rc = gs["r_c"].as_f64().unwrap() as f32; let ctc = gs["ctc_r"].as_f64().unwrap() as f32; let pt = gs["ctc_proper_time"].as_f64().unwrap() as f32;
    let mut kids: Vec<S> = vec![
        txr(140.0, 190.0, 64.0, XB, IVORY, "start", en(t, 0.2, 0.7), 30.0, "A universe where you can meet your past"),
        txr(140.0, 250.0, 34.0, REG, MUTED, "start", en(t, 0.6, 0.7), 20.0, "Light cones tip over as you move away from the centre."),
    ];
    // light cones along r
    let (ox, oy, sc) = (240.0, 640.0, 760.0); // r axis: ox + r*sc/ (ctc*1.2)
    let rmax = 1.5f32; let sx = |r: f32| ox + r / rmax * 1400.0;
    kids.push(line(ox - 40.0, oy + 120.0, ox + 1480.0, oy + 120.0, DIM, 3.0, en(t, 0.8, 0.5)));
    kids.push(tx(ox + 1480.0, oy + 170.0, 30.0, SEMI, MUTED, "end", en(t, 0.8, 0.5), "distance from the centre  r"));
    let _ = sc;
    for j in 0..9 {
        let r = j as f32 * rmax / 8.0; let k = en(t, 1.2 + 0.35 * j as f32, 0.5);
        let tilt = (r / rc * 55.0).min(88.0).to_radians(); let half = 35f32.to_radians(); let l = 110.0;
        let col = if r < rc - 0.001 { ICE } else if r > rc + 0.001 { EMBER } else { AMBER };
        let x = sx(r); let y = oy + 60.0;
        let (a1, a2) = (tilt + half, tilt - half);
        let p1 = (x + l * a1.sin(), y - l * a1.cos()); let p2 = (x + l * a2.sin(), y - l * a2.cos());
        kids.push(fframes::svgr!(<g opacity={k}>
            {poly(&[(x, y), p1, p2], col, "none", 0.0, 0.18)}
            {line(x, y, p1.0, p1.1, col, 4.0, 1.0)}{line(x, y, p2.0, p2.1, col, 4.0, 1.0)}
            {circ(x, y, 6.0, IVORY, "none", 0.0, 1.0)}
        </g>));
    }
    let krc = en(t, 4.6, 0.6);
    kids.push(dline(sx(rc), oy - 90.0, sx(rc), oy + 120.0, AMBER, 3.0, krc));
    kids.push(tx(sx(rc), oy - 110.0, 32.0, SEMI, AMBER, "middle", krc, &format!("r = {:.4}: the cone's edge lies flat", rc)));
    let kl = en(t, 8.0, 0.7);
    kids.push(tx(sx(ctc), oy + 230.0, 34.0, SEMI, EMBER, "middle", kl, &format!("loop at r = {:.4}", ctc)));
    // a closed loop and its traveller
    let (lx, ly) = (sx(1.18) - 0.0, 330.0);
    let _ = (lx, ly);
    let tl = prog(t, 9.0, 20.0);
    let (cx, cy, rr) = (1500.0, 420.0, 90.0);
    let kloop = en(t, 8.6, 0.6);
    kids.push(fframes::svgr!(<g opacity={kloop}>
        <circle cx={cx} cy={cy} r={rr} fill="none" stroke={EMBER.to_owned()} stroke-width="5" stroke-dasharray="14 10" opacity="0.7"/>
        {glowdot(cx + rr * (std::f32::consts::TAU * tl * 2.0).cos(), cy + rr * (std::f32::consts::TAU * tl * 2.0).sin(), 10.0, AMBER, 1.0)}
    </g>));
    kids.push(txr(cx, cy + 160.0, 32.0, SEMI, IVORY, "middle", en(t, 10.0, 0.6), 14.0, &format!("{:.2} units of the traveller's own time", pt)));
    let kn = en(t, 15.5, 0.7);
    kids.push(g(kn, 30.0, vec![frame(140.0, 840.0, 1640.0, 150.0, 18.0, PANEL, DIM, 2.0, 1.0),
        tx(180.0, 905.0, 34.0, SEMI, ICE, "start", 1.0, "How we know the numbers are right"),
        tx(180.0, 960.0, 32.0, REG, MUTED, "start", 1.0, &format!("The light-cone equations agree to {:.1e}. A geodesic's length error is {:.1e}.", gs["max_null_contract_gap"].as_f64().unwrap(), gs["geo_norm_err"].as_f64().unwrap()))]));
    fframes::svgr!(<g>{ripples(1500.0, 420.0, t, 8.6, 3, 380.0, EMBER, 0.4)}{kids}</g>)
}

fn b_physlib(t: f32, i: usize) -> S {
    let p = &crate::data::D["physlibCounterexamples"][i];
    let id = p["id"].as_str().unwrap(); let kind = p["kind"].as_str().unwrap();
    let (title, plain, big, small) = match i {
        0 => ("The Higgs claim", "The library said every smooth, non-negative function can be written as φ†φ. This quartic never goes negative, yet cannot be written that way.", "x²y² + y²z² + z²x² + t⁴ − 4xyzt  ≥  0", "never negative · not a sum of squares"),
        1 => ("The runaway capacity", "A channel that carries 1 bit looked like it carried n ln 2 per n copies. That grows forever, so Lean's supremum fell back to 0.", "1 bit   vs   n ln 2  →  ∞", "sSup of an unbounded set is 0 in Lean"),
        _ => ("Negative mass", "Let the mass be a signed map and the total can still be 1. The inertia tensor then goes negative and the textbook bound breaks.", "ρ(f) = 2f(0) − f(e₁)   gives   diag(0, −1, −1)", "I₁ ≤ I₂ + I₃  fails"),
    };
    let k = en(t, 0.2, 0.6);
    let (l1, l2) = plain.split_once(". ").map(|(a, b)| (format!("{}.", a), b.to_string())).unwrap();
    fframes::svgr!(<g>
        {ripples(1500.0, 420.0, t, 0.3, 4, 520.0, EMBER, 0.4)}
        {txr(140.0, 190.0, 30.0, SEMI, AMBER, "start", k, 20.0, &format!("PHYSLIB BUG {}  ·  {}", i + 1, id))}
        {txr(140.0, 300.0, 88.0, XB, IVORY, "start", en(t, 0.3, 0.7), 40.0, title)}
        {txr(140.0, 370.0, 32.0, REG, MUTED, "start", en(t, 0.6, 0.6), 18.0, kind)}
        {txr(140.0, 470.0, 38.0, REG, IVORY, "start", en(t, 1.0, 0.7), 20.0, &l1)}
        {txr(140.0, 535.0, 38.0, REG, IVORY, "start", en(t, 2.0, 0.7), 20.0, &l2)}
        {g(en(t, 2.4, 0.7), 30.0, vec![frame(140.0, 700.0, 1640.0, 200.0, 20.0, PANEL, EMBER, 2.0, 1.0), tx(960.0, 800.0, 46.0, SEMI, AMBER, "middle", 1.0, big), tx(960.0, 860.0, 30.0, REG, MUTED, "middle", 1.0, small)])}
    </g>)
}

fn b_end(t: f32) -> S {
    fframes::svgr!(<g>
        {hole(960.0, 420.0, 110.0, t, en(t, 0.0, 1.0))}{ripples(960.0, 420.0, t, 0.2, 4, 700.0, AMBER, 0.5)}
        {txr(960.0, 760.0, 76.0, XB, IVORY, "middle", en(t, 0.6, 0.8), 30.0, "Always ask: what did I assume?")}
        {txr(960.0, 830.0, 38.0, REG, MUTED, "middle", en(t, 1.2, 0.8), 20.0, "Proofs check the maths. You check the setup.")}
    </g>)
}

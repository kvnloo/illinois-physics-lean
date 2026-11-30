//! Film 3: "Three bugs in a physics library" (film-physlib-discoveries.mp4)
//! Content from docs/data/paper-data.json `physlibCounterexamples` (status there: "Diagnosed (WHY.txt); Lean formalization queued").
//! The film therefore says "diagnosed", never "proved in Lean".
use crate::kit::*;

pub const BEAT: f32 = 0.56076; // Hiding Your Reality: 106.997 BPM, residual 4.0 ms, downbeat phase 0 at track 0.047 s
pub const TOTAL_BEATS: f32 = 214.0; // 120.0 s
pub const TAG: &str = "FILM 3 · THREE BUGS IN PHYSLIB";

pub struct Sc { pub name: &'static str, pub a: f32, pub b: f32 }
pub fn scenes() -> Vec<Sc> {
    let v = [("Hook", 0.0, 8.0), ("Motzkin", 8.0, 64.0), ("Capacity", 64.0, 120.0), ("Mass", 120.0, 176.0), ("End", 176.0, 214.0)];
    v.iter().map(|(n, a, b)| Sc { name: n, a: a * BEAT, b: b * BEAT }).collect()
}
pub fn total() -> f32 { TOTAL_BEATS * BEAT }

pub fn draw(t: f32) -> S {
    let sc = scenes();
    let idx = sc.iter().rposition(|s| t >= s.a).unwrap_or(0);
    let s = &sc[idx];
    let lt = t - s.a;
    let body = match s.name { "Hook" => hook(lt), "Motzkin" => motzkin(lt), "Capacity" => capacity(lt), "Mass" => mass(lt), _ => end(lt) };
    fframes::svgr!(<g>{bg(t, total())}{body}{chrome(TAG, t)}</g>)
}

fn badge(t: f32, a: f32, n: &str, name: &str) -> S {
    let k = en(t, a, 0.5);
    fframes::svgr!(<g>{g(k, 20.0, vec![circ(150.0, 160.0, 38.0, COPPER, "none", 0.0, 1.0), tx(150.0, 175.0, 44.0, XB, IVORY, "middle", 1.0, n)])}
        {txr(214.0, 178.0, 52.0, XB, IVORY, "start", k, 20.0, name)}</g>)
}

fn hook(t: f32) -> S {
    // Three claims stamped "accepted", then each struck.
    let rows = ["Every positive map is φ†φ", "Capacity is an sSup that converges", "Mass can have any sign"];
    let mut kids: Vec<S> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let a = 0.3 + i as f32 * 0.7; let y = 430.0 + i as f32 * 150.0;
        let k = en(t, a, 0.4);
        kids.push(txr(240.0, y, 64.0, SEMI, IVORY, "start", k, 30.0, r));
        let w = 1100.0 * io(prog(t, 2.6 + i as f32 * 0.35, 3.0 + i as f32 * 0.35));
        kids.push(rect(230.0, y - 22.0, w, 7.0, 3.0, COPPER_HI, 1.0));
    }
    fframes::svgr!(<g>{kids}
        {txr(960.0, 250.0, 84.0, XB, IVORY, "middle", en(t, 0.0, 0.4), 40.0, "A physics library said:")}
        {txr(960.0, 1000.0, 44.0, SEMI, COPPER_HI, "middle", en(t, 3.6, 0.4), 20.0, "Each one is wrong. Here is why.")}
    </g>)
}

fn motzkin(t: f32) -> S {
    // f(x,y,z,t) with x=y=z=1: 3 + t⁴ − 4t, non-negative, touches 0 at t = 1.
    let ox = 220.0; let oy = 850.0; let sx = 360.0; let sy = 90.0;
    let k = en(t, 0.2, 0.5);
    let draw_k = prog(t, 1.5, 6.5);
    let mut pts = Vec::new();
    let n = (80.0 * draw_k) as i32;
    for i in 0..=n { let x = i as f32 / 80.0 * 1.9; let y = 3.0 + x.powi(4) - 4.0 * x; pts.push((ox + x * sx, oy - y * sy)); }
    let kz = en(t, 6.6, 0.5);
    let u = ((t - 8.0) / 8.0).clamp(0.0, 1.0);
    let dots = en(t, 10.0, 0.5);
    fframes::svgr!(<g>{badge(t, 0.0, "1", "Motzkin quartic")}
        {txr(214.0, 238.0, 34.0, REG, MUTED, "start", en(t, 0.3, 0.5), 20.0, "Physlib.Particles.StandardModel.HiggsBoson · gauge_orbit_surject")}
        {line(ox - 20.0, oy, ox + 1.95 * sx, oy, EDGE, 4.0, k)}{line(ox, oy + 20.0, ox, oy - 3.4 * sy, EDGE, 4.0, k)}
        {pline(&pts, IVORY, 7.0, 1.0)}
        {circ(ox + sx, oy, 18.0, GREEN, "none", 0.0, kz)}
        {dline(ox + sx, oy, ox + sx, oy + 56.0, GREEN, 3.0, kz)}
        {tx(ox + sx, oy + 90.0, 34.0, SEMI, GREEN, "middle", kz, "min = 0 at t = 1")}
        {tx(ox - 24.0, oy - 3.0 * sy, 32.0, SEMI, MUTED, "end", k, "f")}
        {g(en(t, 2.0, 0.5), 30.0, vec![card(1120.0, 330.0, 700.0, 250.0, 1.0),
            tx(1160.0, 400.0, 34.0, SEMI, MUTED, "start", 1.0, "f ≥ 0 by AM-GM, real-analytic"),
            tx(1160.0, 470.0, 36.0, REG, IVORY, "start", 1.0, "x²y² + y²z² + z²x² + t⁴ − 4xyzt"),
            tx(1160.0, 540.0, 32.0, REG, MUTED, "start", en(t, 3.0, 0.4), "(slice shown: x = y = z = 1)")])}
        {g(en(t, 5.0, 0.5), 30.0, vec![card(1120.0, 620.0, 700.0, 280.0, 1.0),
            tx(1160.0, 690.0, 34.0, SEMI, COPPER_HI, "start", 1.0, "Library claim"),
            tx(1160.0, 750.0, 36.0, REG, IVORY, "start", 1.0, "every such f = φ†φ"),
            tx(1160.0, 830.0, 36.0, SEMI, COPPER_HI, "start", en(t, 7.2, 0.5), "but f is not a sum of 4 squares")])}
        {tx(960.0, 1046.0, 28.0, REG, MUTED, "middle", dots * (1.0 - u * 0.0), "Status: diagnosed (WHY.txt). Lean formalization queued.")}
    </g>)
}

fn capacity(t: f32) -> S {
    // One use of the identity channel is 1 bit. n copies on the maximally mixed state give n·ln 2, unbounded.
    let ox = 220.0; let oy = 860.0; let bw = 44.0; let gap = 18.0; let sc = 58.0; // height per nat... ln2·n
    let mut kids: Vec<S> = vec![line(ox - 20.0, oy, ox + 12.0 * (bw + gap) + 20.0, oy, EDGE, 4.0, 1.0)];
    for n in 1..=12 {
        let k = en(t, 1.0 + n as f32 * 0.3, 0.4);
        let h = (n as f32) * std::f32::consts::LN_2 * sc * k;
        let x = ox + (n as f32 - 1.0) * (bw + gap);
        kids.push(rect(x, oy - h, bw, h.max(0.01), 6.0, if n == 1 { GREEN } else { "#2F6FD0" }, 1.0));
        kids.push(tx(x + bw * 0.5, oy + 40.0, 28.0, SEMI, MUTED, "middle", k, &n.to_string()));
    }
    let top = oy - 12.0 * std::f32::consts::LN_2 * sc;
    fframes::svgr!(<g>{badge(t, 0.0, "2", "Quantum capacity")}
        {txr(214.0, 238.0, 34.0, REG, MUTED, "start", en(t, 0.3, 0.5), 20.0, "CPTPMap.quantumCapacity_eq_piProd_coherentInfo")}
        {kids}
        {tx(ox + 6.0 * (bw + gap), oy + 92.0, 30.0, SEMI, MUTED, "middle", en(t, 1.0, 0.5), "n copies of the identity on one qubit")}
        {dline(ox, top, ox + 12.0 * (bw + gap), top, COPPER_HI, 3.0, en(t, 5.2, 0.4))}
        {tx(ox + 12.0 * (bw + gap) + 10.0, top - 14.0, 30.0, SEMI, COPPER_HI, "end", en(t, 5.2, 0.4), "n ln 2  →  ∞")}
        {g(en(t, 5.0, 0.5), 30.0, vec![card(1180.0, 330.0, 640.0, 560.0, 1.0),
            tx(1220.0, 400.0, 34.0, SEMI, GREEN, "start", 1.0, "True capacity of Λ = id on Fin 2"),
            tx(1220.0, 470.0, 64.0, XB, GREEN, "start", 1.0, "1 bit"),
            tx(1220.0, 560.0, 34.0, SEMI, COPPER_HI, "start", en(t, 7.0, 0.5), "Lean's sSup of an unbounded set"),
            tx(1220.0, 630.0, 64.0, XB, COPPER_HI, "start", en(t, 7.4, 0.5), "collapses to 0"),
            tx(1220.0, 690.0, 30.0, REG, MUTED, "start", en(t, 7.4, 0.5), "Real.sSup_of_not_bddAbove"),
            tx(1220.0, 770.0, 30.0, REG, MUTED, "start", en(t, 11.0, 0.5), "also: no 1/ln 2 nats→bits, wrong marginal"),
            tx(1220.0, 826.0, 30.0, SEMI, COPPER_HI, "start", en(t, 11.0, 0.5), "3 bugs in one statement")])}
        {tx(960.0, 1046.0, 28.0, REG, MUTED, "middle", en(t, 12.0, 0.5), "Status: diagnosed (WHY.txt). Lean formalization queued.")}
    </g>)
}

fn mass(t: f32) -> S {
    // ρ(f) = 2 f(0) − f(e₁): a +2 mass at the origin and a −1 mass at e₁. Total mass 1; inertia diag(0, −1, −1).
    let ox = 520.0; let oy = 640.0; let un = 300.0;
    let k = en(t, 1.0, 0.6); let k2 = en(t, 2.4, 0.6);
    let mut kids: Vec<S> = vec![line(ox - 200.0, oy, ox + un + 260.0, oy, EDGE, 4.0, en(t, 0.3, 0.5))];
    kids.push(circ(ox, oy, 66.0, GREEN, IVORY, 4.0, k));
    kids.push(tx(ox, oy + 14.0, 44.0, XB, NAVY0, "middle", k, "+2"));
    kids.push(tx(ox, oy + 130.0, 32.0, SEMI, MUTED, "middle", k, "origin"));
    kids.push(circ(ox + un, oy, 36.0, COPPER, IVORY, 4.0, k2));
    kids.push(tx(ox + un, oy + 12.0, 34.0, XB, IVORY, "middle", k2, "−1"));
    kids.push(tx(ox + un, oy + 130.0, 32.0, SEMI, MUTED, "middle", k2, "e₁"));
    let tm = en(t, 4.2, 0.5);
    fframes::svgr!(<g>{badge(t, 0.0, "3", "Signed mass")}
        {txr(214.0, 238.0, 34.0, REG, MUTED, "start", en(t, 0.3, 0.5), 20.0, "principal_axes_of_inertia_bound · RigidBody 3")}
        {kids}
        {txr(ox + 0.5 * un, oy - 210.0, 44.0, SEMI, IVORY, "middle", en(t, 3.4, 0.5), 20.0, "ρ(f) = 2f(0) − f(e₁)")}
        {txr(ox + 0.5 * un, oy - 140.0, 36.0, REG, MUTED, "middle", tm, 20.0, "total mass ρ(1) = 1")}
        {g(en(t, 6.0, 0.5), 30.0, vec![card(1140.0, 330.0, 680.0, 520.0, 1.0),
            tx(1180.0, 400.0, 34.0, SEMI, MUTED, "start", 1.0, "inertia tensor"),
            tx(1180.0, 480.0, 56.0, XB, IVORY, "start", 1.0, "diag(0, −1, −1)"),
            tx(1180.0, 560.0, 32.0, REG, MUTED, "start", en(t, 8.0, 0.5), "about the centre of mass: diag(0, −2, −2)"),
            tx(1180.0, 650.0, 34.0, SEMI, COPPER_HI, "start", en(t, 9.0, 0.5), "bound I₁ ≤ I₂ + I₃"),
            tx(1180.0, 720.0, 64.0, XB, COPPER_HI, "start", en(t, 9.4, 0.5), "0 ≤ −2  ✗"),
            tx(1180.0, 790.0, 30.0, REG, MUTED, "start", en(t, 10.2, 0.5), "ρ was allowed to be any real-linear map: no positivity")])}
        {tx(960.0, 1046.0, 28.0, REG, MUTED, "middle", en(t, 12.0, 0.5), "Status: diagnosed (WHY.txt). Lean formalization queued.")}
    </g>)
}

fn end(t: f32) -> S {
    let k = en(t, 0.3, 0.6); let k2 = en(t, 1.3, 0.6); let k3 = en(t, 2.4, 0.6); let k4 = en(t, 3.4, 0.6);
    let mut tiles: Vec<S> = Vec::new();
    for (i, (n, nm)) in [("1", "Motzkin quartic"), ("2", "Quantum capacity"), ("3", "Signed mass")].iter().enumerate() {
        let kk = en(t, 0.3 + i as f32 * 0.5, 0.5);
        let x = 240.0 + i as f32 * 480.0;
        tiles.push(g(kk, 24.0, vec![card(x, 560.0, 440.0, 150.0, 1.0), circ(x + 56.0, 635.0, 28.0, COPPER, "none", 0.0, 1.0), tx(x + 56.0, 646.0, 30.0, XB, IVORY, "middle", 1.0, n), tx(x + 106.0, 646.0, 34.0, SEMI, IVORY, "start", 1.0, nm)]));
    }
    fframes::svgr!(<g>{tiles}
        {txr(960.0, 330.0, 96.0, XB, IVORY, "middle", k, 40.0, "Three bugs, found by")}
        {txr(960.0, 440.0, 96.0, XB, COPPER_HI, "middle", k2, 40.0, "trying to break the statement.")}
        {txr(960.0, 820.0, 38.0, REG, MUTED, "middle", k3, 20.0, "Each is diagnosed with a written receipt (WHY.txt). Lean formalization is queued.")}
        {txr(960.0, 950.0, 28.0, REG, MUTED, "middle", k4, 10.0, "Music: “Hiding Your Reality” by Kevin MacLeod (incompetech.com), CC BY 4.0 · No voice. Private repository.")}
    </g>)
}

//! Film 2: "When light cones tip" (film-godel-raychaudhuri.mp4)
//! Cone edges come straight from godelLab.metric_profile (dt/dφ for both null directions); the orbit, caustic
//! curves and every figure come from the verified Lab 1 data in docs/data/paper-data.json.
use crate::kit::*;
use serde_json::Value;
use std::sync::LazyLock;

pub const BEAT: f32 = 0.5; // Floating Cities: 120.0 BPM, residual 4.1 ms; film t = 0 is the downbeat at track 1.043 s
pub const TOTAL_BEATS: f32 = 112.0;
pub const TAG: &str = "FILM 2 · GÖDEL & RAYCHAUDHURI";

pub struct Sc { pub name: &'static str, pub a: f32, pub b: f32 }
pub fn scenes() -> Vec<Sc> {
    let v = [("Hook", 0.0, 4.0), ("ConeScrub", 4.0, 24.0), ("Critical", 24.0, 36.0), ("Loop", 36.0, 52.0), ("Orbit", 52.0, 68.0),
        ("Gap", 68.0, 78.0), ("Caustic", 78.0, 100.0), ("End", 100.0, 112.0)];
    v.iter().map(|(n, a, b)| Sc { name: n, a: a * BEAT, b: b * BEAT }).collect()
}
pub fn total() -> f32 { TOTAL_BEATS * BEAT }

static D: LazyLock<Value> = LazyLock::new(crate::data::load);
fn gl() -> &'static Value { &D["godelLab"] }
fn arr(v: &Value) -> Vec<f32> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect() }
fn rcrit() -> f32 { gl()["summary"]["r_c"].as_f64().unwrap() as f32 }

pub fn draw(t: f32) -> S {
    let sc = scenes();
    let idx = sc.iter().rposition(|s| t >= s.a).unwrap_or(0);
    let s = &sc[idx];
    let lt = t - s.a;
    let body = match s.name {
        "Hook" => hook(lt),
        "ConeScrub" => scrub(lt, s.b - s.a),
        "Critical" => critical(lt),
        "Loop" => ctc_loop(lt),
        "Orbit" => orbit(lt),
        "Gap" => gap(lt),
        "Caustic" => caustic(lt),
        _ => end(lt),
    };
    fframes::svgr!(<g>{bg(t, total())}{body}{chrome(TAG, t)}</g>)
}

fn hook(t: f32) -> S {
    // A light ring that closes on itself: the ray comes back to where it started.
    let cx = 960.0; let cy = 600.0; let r = 250.0;
    let k = en(t, 0.0, 0.5);
    let ang = std::f32::consts::TAU * io(prog(t, 0.2, 1.8));
    let mut trail = Vec::new();
    for i in 0..=((ang / 0.05) as i32) { let a = i as f32 * 0.05 - std::f32::consts::FRAC_PI_2; trail.push((cx + r * a.cos(), cy + r * a.sin())); }
    let a = ang - std::f32::consts::FRAC_PI_2;
    let done = prog(t, 1.8, 2.1);
    fframes::svgr!(<g>
        {circ(cx, cy, r, "none", EDGE, 3.0, k)}
        {pline(&trail, COPPER_HI, 8.0, 1.0)}
        {circ(cx + r * a.cos(), cy + r * a.sin(), 20.0 + 14.0 * done, IVORY, "none", 0.0, 1.0)}
        {txr(960.0, 260.0, 96.0, XB, IVORY, "middle", en(t, 0.0, 0.4), 40.0, "A light ray comes back.")}
        {txr(960.0, 960.0, 44.0, SEMI, MUTED, "middle", en(t, 1.3, 0.4), 20.0, "In Gödel's universe it can return to its own start.")}
    </g>)
}

/// Future light cone at a profile point, in an (arc length, t) plane: edges (1, s+/r) and (-1, -s-/r).
fn cone_at(r_idx: f32, ox: f32, oy: f32, len: f32) -> (S, f32, f32, f32, bool) {
    let mp = gl()["metric_profile"].as_array().unwrap();
    let i0 = (r_idx.floor() as usize).min(mp.len() - 1); let i1 = (i0 + 1).min(mp.len() - 1); let f = r_idx - i0 as f32;
    let get = |k: &str| { let a = mp[i0][k].as_f64().unwrap() as f32; let b = mp[i1][k].as_f64().unwrap() as f32; lerp(a, b, f) };
    let r = get("r"); let sp = get("dt_dphi_plus") / r; let sm = -get("dt_dphi_minus") / r; let gpp = get("g_phiphi");
    let a1 = sp.atan2(1.0); let a2 = sm.atan2(-1.0);
    let a2 = if a2 < a1 { a2 + std::f32::consts::TAU } else { a2 };
    let mut pts = vec![(ox, oy)];
    for i in 0..=24 { let a = lerp(a1, a2, i as f32 / 24.0); pts.push((ox + len * a.cos(), oy - len * a.sin())); }
    let ctc = gpp > 0.0;
    let col = if ctc { COPPER } else { "#2F6FD0" };
    let cone = poly(&pts, col, if ctc { COPPER_HI } else { "#7EB0FF" }, 5.0, 0.85);
    (cone, r, gpp, a1.min(a2), ctc)
}

fn scrub(t: f32, dur: f32) -> S {
    let mp = gl()["metric_profile"].as_array().unwrap();
    let n = mp.len() as f32 - 1.0;
    let rc = rcrit();
    // scrub r from the axis outward, slow through r_c, then hold
    let u = io(prog(t, 0.9, dur - 1.8));
    let (cone, r, gpp, _a, ctc) = cone_at(u * n, 640.0, 780.0, 330.0);
    let k = en(t, 0.1, 0.5);
    // r meter
    let rmax = mp[mp.len() - 1]["r"].as_f64().unwrap() as f32;
    let mx = 1180.0; let mw = 600.0; let my = 640.0;
    let px = mx + r / rmax * mw; let cxm = mx + rc / rmax * mw;
    let gcol = if ctc { COPPER_HI } else { GREEN };
    fframes::svgr!(<g>{head(t, 0.0, "Walk outward from the axis", "The future light cone at each radius r")}
        {line(300.0, 780.0, 980.0, 780.0, EDGE, 3.0, k)}{line(640.0, 800.0, 640.0, 360.0, EDGE, 3.0, k)}
        {cone}
        {tx(990.0, 790.0, 32.0, SEMI, MUTED, "start", k, "arc")}{tx(660.0, 380.0, 32.0, SEMI, MUTED, "start", k, "t")}
        {g(k, 30.0, vec![card(1120.0, 360.0, 700.0, 480.0, 1.0),
            tx(1170.0, 430.0, 34.0, SEMI, MUTED, "start", 1.0, "r"),
            tx(1760.0, 430.0, 56.0, XB, IVORY, "end", 1.0, &format!("{:.3}", r)),
            rect(mx, my, mw, 10.0, 5.0, EDGE, 1.0),
            rect(mx, my, (px - mx).max(0.01), 10.0, 5.0, gcol, 1.0),
            circ(px, my + 5.0, 17.0, gcol, "none", 0.0, 1.0),
            dline(cxm, my - 60.0, cxm, my + 60.0, IVORY, 3.0, 1.0),
            tx(cxm, my - 76.0, 30.0, SEMI, IVORY, "middle", 1.0, "r_c = 0.8814"),
            tx(1170.0, 750.0, 34.0, SEMI, MUTED, "start", 1.0, "g_φφ"),
            tx(1760.0, 750.0, 56.0, XB, gcol, "end", 1.0, &format!("{:+.3}", gpp)),
            tx(1170.0, 810.0, 32.0, REG, if ctc { COPPER_HI } else { MUTED }, "start", 1.0, if ctc { "positive: a circle here is timelike" } else { "negative: circles stay spacelike" })])}
    </g>)
}

fn critical(t: f32) -> S {
    // sinh r crosses 1 at r_c = arcsinh(1)
    let ox = 260.0; let oy = 900.0; let sx = 380.0; let sy = 200.0;
    let rc = rcrit();
    let kc = prog(t, 0.4, 2.6);
    let mut pts = Vec::new();
    let n = (60.0 * kc) as i32;
    for i in 0..=n { let r = i as f32 / 60.0 * 1.6; pts.push((ox + r * sx, oy - r.sinh() * sy)); }
    let kh = en(t, 2.0, 0.5); let kx = en(t, 2.6, 0.5);
    let k = en(t, 0.1, 0.5);
    fframes::svgr!(<g>{head(t, 0.0, "Where the sign flips", "sinh r reaches 1")}
        {line(ox - 20.0, oy, ox + 1.7 * sx, oy, EDGE, 4.0, k)}{line(ox, oy + 20.0, ox, oy - 4.0 * sy, EDGE, 4.0, k)}
        {pline(&pts, IVORY, 7.0, 1.0)}
        {dline(ox, oy - sy, ox + 1.7 * sx, oy - sy, COPPER_HI, 4.0, kh)}
        {tx(ox - 24.0, oy - sy + 12.0, 34.0, SEMI, COPPER_HI, "end", kh, "1")}
        {dline(ox + rc * sx, oy, ox + rc * sx, oy - sy, GREEN, 4.0, kx)}
        {circ(ox + rc * sx, oy - sy, 16.0, GREEN, "none", 0.0, kx)}
        {tx(ox + rc * sx, oy + 56.0, 34.0, SEMI, GREEN, "middle", kx, "r_c")}
        {txr(1500.0, 520.0, 72.0, XB, IVORY, "middle", en(t, 2.6, 0.5), 30.0, "r_c = arcsinh(1)")}
        {txr(1500.0, 630.0, 96.0, XB, GREEN, "middle", en(t, 3.0, 0.5), 30.0, "= 0.8814")}
        {txr(1500.0, 720.0, 36.0, REG, MUTED, "middle", en(t, 3.4, 0.5), 20.0, "g_φφ changes sign here")}
    </g>)
}

fn ctc_loop(t: f32) -> S {
    // r = 1.3 r_c: the circle itself is a closed timelike curve. The clock runs once around the loop.
    let s = &gl()["summary"];
    let r1 = s["ctc_r"].as_f64().unwrap() as f32; let tau = s["ctc_proper_time"].as_f64().unwrap() as f32;
    let cx = 640.0; let cy = 640.0; let rr = 300.0;
    let k = en(t, 0.1, 0.5);
    let u = io(prog(t, 0.8, 5.5));
    let ang = std::f32::consts::TAU * u - std::f32::consts::FRAC_PI_2;
    let mut trail = Vec::new();
    for i in 0..=((std::f32::consts::TAU * u / 0.05) as i32) { let a = i as f32 * 0.05 - std::f32::consts::FRAC_PI_2; trail.push((cx + rr * a.cos(), cy + rr * a.sin())); }
    let rc_ring = rcrit() / r1 * rr;
    fframes::svgr!(<g>{head(t, 0.0, "A loop through time", "At r = 1.3 r_c the circle is timelike")}
        {circ(cx, cy, rc_ring, "none", GREEN, 3.0, k * 0.8)}
        {tx(cx, cy + 12.0, 36.0, SEMI, GREEN, "middle", k, "r_c")}
        {circ(cx, cy, rr, "none", EDGE, 3.0, k)}
        {pline(&trail, COPPER_HI, 9.0, 1.0)}
        {circ(cx + rr * ang.cos(), cy + rr * ang.sin(), 20.0, IVORY, "none", 0.0, k)}
        {g(en(t, 0.6, 0.5), 30.0, vec![card(1120.0, 360.0, 700.0, 460.0, 1.0),
            tx(1170.0, 430.0, 34.0, SEMI, MUTED, "start", 1.0, "r"),
            tx(1760.0, 430.0, 56.0, XB, IVORY, "end", 1.0, &format!("{:.4}", r1)),
            tx(1170.0, 560.0, 34.0, SEMI, MUTED, "start", 1.0, "proper time once around"),
            tx(1760.0, 650.0, 96.0, XB, COPPER_HI, "end", 1.0, &format!("{:.2}", tau * u)),
            tx(1170.0, 750.0, 32.0, REG, MUTED, "start", 1.0, "ends at 12.55: a closed timelike curve")])}
    </g>)
}

fn orbit(t: f32) -> S {
    // The RK4 null geodesic: it turns around at r_max = r_c (the optical horizon), then comes back.
    let ng = &gl()["null_geodesic"];
    let xs = arr(&ng["x"]); let ys = arr(&ng["y"]);
    let n = xs.len();
    let cx = 640.0; let cy = 700.0; let sc = 370.0;
    let u = io(prog(t, 0.6, 6.4));
    let upto = ((n - 1) as f32 * u) as usize;
    let pts: Vec<(f32, f32)> = (0..=upto).map(|i| (cx + xs[i] * sc, cy - ys[i] * sc)).collect();
    let k = en(t, 0.1, 0.5);
    let rc = rcrit();
    fframes::svgr!(<g>{head(t, 0.0, "A light ray that can't leave", "RK4 null geodesic, turning at the optical horizon")}
        {circ(cx, cy, rc * sc, "none", GREEN, 4.0, k)}
        {tx(cx + rc * sc * 0.72, cy - rc * sc * 0.72 - 16.0, 32.0, SEMI, GREEN, "start", k, "r_max = r_c")}
        {circ(cx, cy, 8.0, MUTED, "none", 0.0, k)}
        {pline(&pts, COPPER_HI, 6.0, 1.0)}
        {circ(pts.last().unwrap().0, pts.last().unwrap().1, 14.0, IVORY, "none", 0.0, k)}
        {g(en(t, 0.8, 0.5), 30.0, vec![card(1120.0, 360.0, 700.0, 420.0, 1.0),
            tx(1170.0, 430.0, 34.0, SEMI, MUTED, "start", 1.0, "turning radius"),
            tx(1760.0, 500.0, 72.0, XB, GREEN, "end", 1.0, &format!("{:.4}", gl()["summary"]["geo_r_max"].as_f64().unwrap())),
            tx(1170.0, 600.0, 34.0, SEMI, MUTED, "start", 1.0, "null-norm drift"),
            tx(1760.0, 670.0, 64.0, XB, IVORY, "end", en(t, 3.2, 0.5), "3.9e-13"),
            tx(1170.0, 740.0, 30.0, REG, MUTED, "start", 1.0, "matches r_c = arcsinh(1)")])}
    </g>)
}

fn gap(t: f32) -> S {
    // 20 random null vectors: G(k,k) = Ric(k,k) held to 1.4e-14. Twenty boxes tick in; no per-ray numbers are shown.
    let mut kids: Vec<S> = Vec::new();
    for i in 0..20 {
        let col = (i % 10) as f32; let row = (i / 10) as f32;
        let x = 200.0 + col * 160.0; let y = 480.0 + row * 170.0;
        let ki = en(t, 0.2 + i as f32 * 0.14, 0.35);
        kids.push(g(ki, 18.0, vec![frame(x, y, 130.0, 130.0, 18.0, NAVY1, EDGE, 2.0, 1.0), tick(x + 65.0, y + 66.0, 28.0, GREEN, prog(t, 0.35 + i as f32 * 0.14, 0.7 + i as f32 * 0.14))]));
    }
    fframes::svgr!(<g>{head(t, 0.0, "Does the geometry match the matter?", "20 random null vectors, G(k,k) against Ric(k,k)")}{kids}
        {txr(960.0, 920.0, 70.0, XB, GREEN, "middle", en(t, 3.4, 0.5), 30.0, "largest gap 1.4e-14")}
    </g>)
}

fn caustic(t: f32) -> S {
    // Raychaudhuri focusing: θ plunges to −∞ at a finite affine parameter. Curves are the stored RK4 runs.
    let rz = &gl()["raychaudhuri_zero"]; let rcv = &gl()["raychaudhuri_conv"];
    let (lz, tz) = (arr(&rz["lam"]), arr(&rz["theta"])); let (lc, tc) = (arr(&rcv["lam"]), arr(&rcv["theta"]));
    let ox = 220.0; let oy = 380.0; let w = 900.0; let h = 560.0; // theta plotted from 0 (top) down to -60 (clamped)
    let lmax = 1.7f32; let tmin = -60.0f32;
    let map = |l: f32, th: f32| (ox + l / lmax * w, oy + (th.max(tmin) / tmin) * h);
    let u1 = prog(t, 0.6, 4.6); let u2 = prog(t, 5.6, 9.2);
    let seg = |ls: &Vec<f32>, ts: &Vec<f32>, u: f32| -> Vec<(f32, f32)> {
        let n = ls.len(); let upto = ((n - 1) as f32 * u) as usize;
        (0..=upto).filter(|&i| ts[i] > tmin * 1.0 || i == 0 || ts[i - 1] > tmin).map(|i| map(ls[i], ts[i])).collect()
    };
    let p1 = seg(&lz, &tz, u1); let p2 = seg(&lc, &tc, u2);
    let k = en(t, 0.1, 0.5);
    let s = &gl()["summary"];
    let xs1 = ox + 1.5708 / lmax * w; let xs2 = ox + 0.78125 / lmax * w; let xs3 = ox + 1.0 / lmax * w;
    fframes::svgr!(<g>{head(t, 0.0, "Light beams focus", "Raychaudhuri: expansion θ falls to −∞ at a finite λ")}
        {line(ox, oy, ox + w + 20.0, oy, EDGE, 4.0, k)}{line(ox, oy - 20.0, ox, oy + h + 20.0, EDGE, 4.0, k)}
        {tx(ox + w + 20.0, oy + 50.0, 32.0, SEMI, MUTED, "end", k, "λ")}{tx(ox - 20.0, oy - 20.0, 32.0, SEMI, MUTED, "end", k, "θ")}
        {pline(&p1, COPPER_HI, 7.0, 1.0)}
        {dline(xs1, oy - 10.0, xs1, oy + h + 10.0, COPPER_HI, 3.0, en(t, 4.4, 0.4))}
        {pline(&p2, GREEN, 7.0, 1.0)}
        {dline(xs2, oy - 10.0, xs2, oy + h + 10.0, GREEN, 3.0, en(t, 9.0, 0.4))}
        {dline(xs3, oy - 10.0, xs3, oy + h + 10.0, MUTED, 3.0, en(t, 11.0, 0.4))}
        {g(en(t, 4.2, 0.5), 30.0, vec![card(1240.0, 360.0, 580.0, 230.0, 1.0),
            tx(1280.0, 430.0, 32.0, SEMI, COPPER_HI, "start", 1.0, "θ₀ = 0"),
            tx(1280.0, 500.0, 44.0, XB, IVORY, "start", 1.0, &format!("caustic at {:.3}", s["caustic_theta0_0_rk4"].as_f64().unwrap())),
            tx(1280.0, 556.0, 32.0, REG, MUTED, "start", 1.0, &format!("exact π/2 = {:.3}", s["caustic_theta0_0_exact"].as_f64().unwrap()))])}
        {g(en(t, 9.0, 0.5), 30.0, vec![card(1240.0, 620.0, 580.0, 250.0, 1.0),
            tx(1280.0, 690.0, 32.0, SEMI, GREEN, "start", 1.0, "θ₀ = −2"),
            tx(1280.0, 760.0, 44.0, XB, IVORY, "start", 1.0, &format!("caustic at {:.5}", s["caustic_theta0_neg2_rk4"].as_f64().unwrap())),
            tx(1280.0, 816.0, 32.0, REG, MUTED, "start", en(t, 11.0, 0.4), &format!("flat space: {}", s["caustic_theta0_neg2_flat"].as_f64().unwrap() as i32))])}
    </g>)
}

fn end(t: f32) -> S {
    let k = en(t, 0.2, 0.6); let k2 = en(t, 1.2, 0.6); let k3 = en(t, 2.4, 0.6); let k4 = en(t, 3.4, 0.6);
    fframes::svgr!(<g>
        {txr(960.0, 380.0, 100.0, XB, IVORY, "middle", k, 40.0, "Focusing alone")}
        {txr(960.0, 500.0, 100.0, XB, COPPER_HI, "middle", k2, 40.0, "doesn't forbid time loops.")}
        {txr(960.0, 640.0, 40.0, REG, MUTED, "middle", k3, 20.0, "Gödel: null energy holds and closed timelike curves exist.")}
        {txr(960.0, 710.0, 40.0, REG, MUTED, "middle", k3, 20.0, "Ruling them out needs a global condition: Cauchy horizons.")}
        {txr(960.0, 940.0, 28.0, REG, MUTED, "middle", k4, 10.0, "Music: “Floating Cities” by Kevin MacLeod (incompetech.com), CC BY 4.0 · No voice. Numbers: Lab 1, verified in Python/NumPy. Private repository.")}
    </g>)
}

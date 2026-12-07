//! Data gate: every number a film shows is asserted against data/paper-data.json (read at compile time).
use serde_json::Value;
use std::sync::LazyLock;

pub const RAW: &str = include_str!("../data/paper-data.json");
pub static D: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(RAW).expect("paper-data.json"));

pub fn check() {
    let d = &*D;
    let ex = d["exercises"].as_array().unwrap();
    assert_eq!(ex.len(), 12, "12 exercises");
    assert_eq!(crate::lessons::QS.len(), 12);
    // fragments that must appear in each exercise's wrongCode
    let want: [(&str, &[&str]); 12] = [
        ("equalDisplacement", &["(2 : ℝ)^2 - 1^2", "1^2 - 0^2"]),
        ("doubleTime", &["(1 : ℝ) * (2 * 1)^2 / 2", "2 * (1 * 1^2 / 2)"]),
        ("opposingForces", &["((6 : ℝ) - 2) / 2", "(6 + 2) / 2"]),
        ("internalPair", &["(-(3 : ℝ)) + 3", "2 * 3"]),
        ("netWork", &["(2 : ℝ) * 2 * 1", "2 * 2^2 - 2 * 0^2"]),
        ("springEnergy", &["(2 : ℝ) * (2 * 1)^2 / 2", "2 * (2 * 1^2 / 2)"]),
        ("oscillatorEnergy", &["(0 : ℝ) + 2 * 1^2 / 2", "= 0"]),
        ("oscillatorFrequency", &["(2 : ℝ) = 4 * 1"]),
        ("seriesCapacitors", &["(2 : ℝ) / 2", "2 + 2"]),
        ("lorentzInterval", &["(5 : ℝ) - 3/5 * 0)^2 - (0 - 3/5 * 5)^2", "5^2 - 0^2"]),
        ("properTimeSquare", &["(2 : ℝ)^2 - 1^2", "2^2 + 1^2"]),
        ("matterWave", &["(12 : ℝ) / (2 * 3)", "2 * ((12 : ℝ) / 3)"]),
    ];
    for (i, (id, frags)) in want.iter().enumerate() {
        let e = &ex[i];
        assert_eq!(e["id"], *id, "exercise order {i}");
        assert_eq!(crate::lessons::QS[i].id, *id, "lesson order {i}");
        assert_eq!(e["no"].as_str().unwrap(), format!("{:02}", i + 1));
        let w = e["wrongCode"].as_str().unwrap();
        for f in frags.iter() { assert!(w.contains(f), "{id}: wrongCode lacks {f:?}"); }
        assert!(e["leanCode"].as_str().unwrap().contains("theorem"), "{id}: no theorem");
    }
    // (truth, wrong) numbers on screen, recomputed from the wrongCode arithmetic
    let sums: [(f32, f32); 12] = [
        (2.0f32.powi(2) - 1.0, 1.0), (1.0 * 4.0 / 2.0, 2.0 * (1.0 / 2.0)), ((6.0 - 2.0) / 2.0, (6.0 + 2.0) / 2.0), (-3.0 + 3.0, 6.0),
        (2.0 * 2.0 * 1.0, 2.0 * 4.0 - 0.0), (2.0 * 4.0 / 2.0, 2.0 * (2.0 / 2.0)), (1.0, 0.0), (2.0, 4.0), (2.0 / 2.0, 2.0 + 2.0),
        (25.0, 5.0f32.powi(2) - 3.0f32.powi(2)), (3.0, 5.0), (12.0 / 6.0, 2.0 * 4.0),
    ];
    for (i, q) in crate::lessons::QS.iter().enumerate() {
        let (r, w): (f32, f32) = (q.right.parse().unwrap(), q.wrong.parse().unwrap());
        let (a, b) = sums[i];
        // Lorentz: truth is the invariant 25 (t'^2 - x'^2 with gamma), the wrong side drops gamma: 5^2 - 3^2 = 16.
        assert!(a == r && b == w, "lesson {i} ({}): data {a},{b} vs shown {r},{w}", q.id);
    }
    // Gödel lab
    let gs = &d["godelLab"]["summary"];
    let rc = gs["r_c"].as_f64().unwrap();
    assert!((rc - 1.0f64.asinh()).abs() < 1e-12 && format!("{rc:.4}") == "0.8814");
    assert_eq!(format!("{:.4}", gs["ctc_r"].as_f64().unwrap()), "1.1458");
    assert_eq!(format!("{:.2}", gs["ctc_proper_time"].as_f64().unwrap()), "12.55");
    assert_eq!(format!("{:.1e}", gs["max_null_contract_gap"].as_f64().unwrap()), "1.4e-14");
    assert_eq!(format!("{:.1e}", gs["geo_norm_err"].as_f64().unwrap()), "3.9e-13");
    // Physlib bugs
    let pc = d["physlibCounterexamples"].as_array().unwrap();
    let ids: Vec<&str> = pc.iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["6V2OC", "QI-cap-nCopy", "LL32-PAEB"]);
    let all = serde_json::to_string(pc).unwrap();
    for f in ["x²y² + y²z² + z²x² + t⁴ − 4xyzt", "n ln 2", "Real.sSup_of_not_bddAbove", "2f(0) − f(e₁)", "diag(0, −1, −1)", "I₁ ≤ I₂ + I₃"] {
        assert!(all.contains(f), "physlib data lacks {f:?}");
    }
}

//! Data gate: every number a film shows is asserted against docs/data/paper-data.json (read at compile time).
use serde_json::Value;

pub const RAW: &str = include_str!("../../docs/data/paper-data.json");
pub fn load() -> Value { serde_json::from_str(RAW).expect("paper-data.json") }

pub fn check() {
    let d = load();
    let ex = d["exercises"].as_array().unwrap();
    assert_eq!(ex.len(), 12, "12 exercises");
    // Film 1: each refuted pair on screen must match the exercise's wrongCode.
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
    for (id, frags) in want {
        let e = ex.iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("exercise {id}"));
        let w = e["wrongCode"].as_str().unwrap();
        for f in frags { assert!(w.contains(f), "{id}: wrongCode lacks {f:?}"); }
        assert!(e["leanCode"].as_str().unwrap().contains("theorem"), "{id}: no theorem");
    }
    for (i, p) in crate::film1::PAIRS.iter().enumerate() { assert_eq!(ex[i]["id"], p.0, "pair order"); }
    // Film 1 spoken-on-screen sums, recomputed from the wrongCode arithmetic.
    let sums: [(f32, f32); 12] = [(2.0f32.powi(2) - 1.0, 1.0), (1.0 * 4.0 / 2.0, 2.0 * (1.0 / 2.0)), ((6.0 - 2.0) / 2.0, (6.0 + 2.0) / 2.0), (-3.0 + 3.0, 6.0),
        (4.0, 2.0 * 4.0 - 0.0), (2.0 * 4.0 / 2.0, 2.0 * (2.0 / 2.0)), (1.0, 0.0), (2.0, 4.0), (1.0, 4.0), ((5.0f32 - 0.0).powi(2) - (0.0f32 - 3.0).powi(2), 25.0), (3.0, 5.0), (12.0 / 6.0, 2.0 * 4.0)];
    // (oscillatorEnergy shows 1 vs 0; lorentz shows 16 vs 25; these are lhs, rhs of each wrongCode)
    let mut shown = [(0.0f32, 0.0f32); 12];
    for (i, p) in crate::film1::PAIRS.iter().enumerate() {
        let (l, r): (f32, f32) = (p.2.parse().unwrap(), p.3.parse().unwrap());
        shown[i] = (l, r);
    }
    // lorentzInterval's two sides are 16 and 25 (shown as 25 ≠ 16 with the right-hand side first).
    for i in 0..12 {
        let (a, b) = sums[i];
        let (s0, s1) = shown[i];
        assert!((a == s0 && b == s1) || (a == s1 && b == s0), "film1 pair {i}: data {a},{b} vs shown {s0},{s1}");
    }
    // Gödel Lab 1
    let gs = &d["godelLab"]["summary"];
    let rc = gs["r_c"].as_f64().unwrap();
    assert!((rc - (1.0f64).asinh()).abs() < 1e-12 && format!("{rc:.4}") == "0.8814");
    assert_eq!(format!("{:.4}", gs["ctc_r"].as_f64().unwrap()), "1.1458");
    assert_eq!(format!("{:.2}", gs["ctc_proper_time"].as_f64().unwrap()), "12.55");
    assert!((gs["ctc_r"].as_f64().unwrap() - 1.3 * rc).abs() < 1e-9, "CTC sample at 1.3 r_c");
    assert_eq!(format!("{:.1e}", gs["max_null_contract_gap"].as_f64().unwrap()), "1.4e-14");
    assert_eq!(format!("{:.1e}", gs["geo_norm_err"].as_f64().unwrap()), "3.9e-13");
    assert_eq!(format!("{:.3}", gs["caustic_theta0_0_rk4"].as_f64().unwrap()), "1.567");
    assert_eq!(format!("{:.3}", gs["caustic_theta0_0_exact"].as_f64().unwrap()), "1.571");
    assert_eq!(format!("{:.5}", gs["caustic_theta0_neg2_rk4"].as_f64().unwrap()), "0.78125");
    assert_eq!(gs["caustic_theta0_neg2_flat"].as_f64().unwrap(), 1.0);
    assert_eq!(gs["dust_eq"]["ricci_uu"].as_f64().unwrap(), 2.0);
    assert_eq!(d["godelLab"]["metric_profile"].as_array().unwrap().len(), 60);
    // Physlib
    let pc = d["physlibCounterexamples"].as_array().unwrap();
    let ids: Vec<&str> = pc.iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["6V2OC", "QI-cap-nCopy", "LL32-PAEB"]);
    let all = serde_json::to_string(pc).unwrap();
    for f in ["x²y² + y²z² + z²x² + t⁴ − 4xyzt", "n ln 2", "Real.sSup_of_not_bddAbove", "2f(0) − f(e₁)", "diag(0, −1, −1)", "I₁ ≤ I₂ + I₃", "Diagnosed (WHY.txt)"] {
        assert!(all.contains(f), "physlib data lacks {f:?}");
    }
    let es = d["empiricalStrategies"].as_array().unwrap();
    let dp = es.iter().find(|e| e["id"] == "direct_physlib").unwrap();
    assert_eq!(dp["outcome"], "6/6 verified outcomes + 3 new bugs");
    assert!(dp["note"].as_str().unwrap().contains("Proved S1, S3, S4, S5, S6") && dp["note"].as_str().unwrap().contains("disproved S2"));
}

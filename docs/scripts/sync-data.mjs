#!/usr/bin/env node
/**
 * Builds docs/data/paper-data.json directly from:
 * - ../IllinoisPhysics.lean & ../WrongAnswers.lean (verbatim Lean 4 theorems + refutations)
 * - <private:local-path>/workspace/physics-agent/labs/lab1_godel_data.json (verified RK4 Godel trajectories)
 * - Overnight Physlib target diagnoses & PHYSICS-MASTER.md empirical metrics
 */
import fs from "fs";
import os from "os";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const docsDir = path.resolve(__dirname, "..");
const repoDir = path.resolve(docsDir, "..");

const illinoisSrc = fs.readFileSync(path.join(repoDir, "IllinoisPhysics.lean"), "utf8");
const wrongSrc = fs.readFileSync(path.join(repoDir, "WrongAnswers.lean"), "utf8");

const lab1Path = process.env.LAB1_JSON ||
  path.join(os.homedir(), ".hermes/profiles/<private:profile-name>/workspace/physics-agent/labs/lab1_godel_data.json");
const lab1 = JSON.parse(fs.readFileSync(lab1Path, "utf8"));

const META = {
  equalDisplacement: {
    no: "01",
    course: "PHYS 211",
    title: "Equal-interval displacement",
    wrongLabel: "Applies equal-displacement property to x(t) = t² (drops constant velocity).",
    simKind: "kinematics_linear_vs_quad",
  },
  doubleTime: {
    no: "02",
    course: "PHYS 211",
    title: "Double elapsed time from rest",
    wrongLabel: "Claims doubling time only doubles displacement instead of 4×.",
    simKind: "quadratic_time_scale",
  },
  opposingForces: {
    no: "03",
    course: "PHYS 211",
    title: "Acceleration under opposing forces",
    wrongLabel: "Adds unsigned force magnitudes fR + fL instead of net signed force.",
    simKind: "opposing_forces",
  },
  internalPair: {
    no: "04",
    course: "PHYS 211",
    title: "Two-cart momentum-rate balance",
    wrongLabel: "Counts internal Newton-third-law pair with the same sign.",
    simKind: "third_law_pair",
  },
  netWork: {
    no: "05",
    course: "PHYS 211",
    title: "Work as kinetic-energy difference",
    wrongLabel: "Omits the factor of 1/2 in ΔK = ½mv₁² − ½mv₀².",
    simKind: "work_kinetic",
  },
  springEnergy: {
    no: "06",
    course: "PHYS 211",
    title: "Double spring extension",
    wrongLabel: "Assumes spring potential energy doubles rather than 4×.",
    simKind: "spring_quadratic",
  },
  oscillatorEnergy: {
    no: "07",
    course: "PHYS 211",
    title: "Phase-independent oscillator energy",
    wrongLabel: "Claims total energy vanishes at maximum extension (x = A, v = 0).",
    simKind: "harmonic_phase",
  },
  oscillatorFrequency: {
    no: "08",
    course: "PHYS 211",
    title: "Quadruple spring stiffness",
    wrongLabel: "Assumes angular frequency ω quadruples (ω ∝ k) rather than doubles (√k).",
    simKind: "stiffness_frequency",
  },
  seriesCapacitors: {
    no: "09",
    course: "PHYS 212",
    title: "Two identical capacitors in series",
    wrongLabel: "Adds series capacitances C + C instead of harmonic half C/2.",
    simKind: "series_capacitors",
  },
  lorentzInterval: {
    no: "10",
    course: "PHYS 225",
    title: "1+1 Lorentz boost preserves interval",
    wrongLabel: "Omits Lorentz γ factor in coordinate boost transformation.",
    simKind: "lorentz_boost",
  },
  properTimeSquare: {
    no: "11",
    course: "PHYS 225",
    title: "Moving clock proper-time square",
    wrongLabel: "Uses Euclidean + signature (t² + x²) instead of Minkowski t² − x².",
    simKind: "proper_time_cone",
  },
  matterWave: {
    no: "12",
    course: "PHYS 214",
    title: "de Broglie wavelength & momentum",
    wrongLabel: "Claims doubling momentum p doubles wavelength λ = h/p.",
    simKind: "de_broglie",
  },
};

// Parse IllinoisPhysics theorems along with line spans & docstrings
const illLines = illinoisSrc.split(/\r?\n/);
const exercises = [];
for (let i = 0; i < illLines.length; i++) {
  if (illLines[i].startsWith("/-- ")) {
    const docStart = i;
    while (i < illLines.length && !illLines[i].includes("-/")) i++;
    const docEnd = i;
    const thStart = i + 1;
    const m = illLines[thStart]?.match(/^theorem\s+(\w+)/);
    if (!m) continue;
    const id = m[1];
    let thEnd = thStart;
    while (thEnd + 1 < illLines.length && illLines[thEnd + 1].trim() !== "") thEnd++;
    const docText = illLines
      .slice(docStart, docEnd + 1)
      .join("\n")
      .replace(/^\/--\s*/, "")
      .replace(/\s*-\/$/, "")
      .replace(/^\d+\.\s*/, "")
      .trim();
    const leanCode = illLines.slice(thStart, thEnd + 1).join("\n");

    // Match in WrongAnswers.lean
    const wLines = wrongSrc.split(/\r?\n/);
    const defIdx = wLines.findIndex((ln) => ln.startsWith(`def ${id} : Prop`));
    const refIdx = wLines.findIndex((ln) => ln.startsWith(`theorem ${id}_refuted`));
    const wrongCode =
      defIdx >= 0 && refIdx >= defIdx
        ? wLines.slice(defIdx, refIdx + 1).join("\n")
        : "";

    exercises.push({
      id,
      ...META[id],
      illinoisLines: [thStart + 1, thEnd + 1],
      wrongLines: defIdx >= 0 ? [defIdx + 1, refIdx + 1] : null,
      docstring: docText,
      leanCode,
      wrongCode,
    });
  }
}

const physlibCounterexamples = [
  {
    id: "6V2OC",
    decl: "Physlib.Particles.StandardModel.HiggsBoson.gauge_orbit_surject",
    file: "Physlib/Particles/StandardModel/HiggsBoson/Basic.lean",
    kind: "Motzkin Quartic Obstruction",
    summary:
      "The library claimed every smooth positive semidefinite map f : SpaceTime -> ℝ factors as φ†φ for a Higgs field φ. The Motzkin quartic f(x,y,z,t) = x²y² + y²z² + z²x² + t⁴ − 4xyzt ≥ 0 (AM-GM) is real-analytic and globally ≥ 0, yet cannot equal a sum of 4 squares even locally in C² around 0.",
    receiptPath: "~/.local/state/boat-lane/results/physlib_target/plt-6V2OC/result/WHY.txt",
    status: "Diagnosed (WHY.txt); Lean formalization queued via activate_item6.sh",
  },
  {
    id: "QI-cap-nCopy",
    decl: "CPTPMap.quantumCapacity_eq_piProd_coherentInfo",
    file: "QuantumInfo/Capacity/Capacity.lean",
    kind: "Unnormalized 1/n + Nats + Wrong Marginal (3 Bugs)",
    summary:
      "For Λ = CPTPMap.id on Fin 2, operational quantum capacity LHS = 1 bit, whereas coherentInfo(I/2^n, id^⊗n) = n ln 2 -> ∞, making Lean's sSup collapse to 0 (Real.sSup_of_not_bddAbove). Also missing 1/ln(2) nats-to-bits conversion, and qConditionalEnt subtracts entropy of traceLeft (retaining reference instead of output marginal).",
    receiptPath: "~/.local/state/boat-lane/results/physlib_target/plt-QI-cap-nCopy/result/WHY.txt",
    status: "Diagnosed (WHY.txt); Lean formalization queued via activate_item6.sh",
  },
  {
    id: "LL32-PAEB",
    decl: "principal_axes_of_inertia_bound",
    file: "Physlib/ClassicalMechanics/RigidBody/Basic.lean",
    kind: "Signed Mass Functional in RigidBody 3",
    summary:
      "RigidBody 3 allows mass functional ρ to be an arbitrary real-linear map without positivity. Setting ρ(f) = 2f(0) − f(e₁) yields total mass ρ(1) = 1 while giving inertiaTensor = diag(0, −1, −1) (and diag(0, −2, −2) about CoM), breaking I₁ ≤ I₂ + I₃.",
    receiptPath: "~/.local/state/boat-lane/results/physlib_target/plt-LL32-PAEB/result/WHY.txt",
    status: "Diagnosed (WHY.txt); Lean formalization queued via activate_item6.sh",
  },
];

const empiricalStrategies = [
  {
    id: "direct_physlib",
    label: "Direct Physlib Targets",
    outcome: "6/6 verified outcomes + 3 new bugs",
    efficiency: 92,
    metricText: "High maintainer value · low VM-h · zero rediscovery",
    note: "Proved S1, S3, S4, S5, S6 + leanchecker; disproved S2 + caught 6V2OC, QI-cap-nCopy, LL32-PAEB.",
  },
  {
    id: "p_lane_b2",
    label: "P-Lane T1 B2 Weighted SA",
    outcome: "7/20 verified beats over LJCR v1.2.1",
    efficiency: 84,
    metricText: "0 LLM tokens · 378.7 CPU-min · deterministic verifier",
    note: "C(65,14,3)<=164, C(68,14,3)<=175, C(90,17,3)<=248, C(32,12,4)<=120, C(42,17,4)<=94, C(41,18,4)<=68, C(49,20,4)<=93.",
  },
  {
    id: "token_ladder",
    label: "TOKEN_LADDER Cheapest-First",
    outcome: "12/14 solved · 0.42–0.69 Mtok/solve",
    efficiency: 74,
    metricText: "4.5×–7× cheaper than unpaced Codex",
    note: "Escalate only on compiling partial proofs; px-large delivers best solves per weighted VM-hour.",
  },
  {
    id: "blind_fc_open",
    label: "Blind formal-conjectures Open",
    outcome: "0/12 post-Dec-2 novel (31/32 known/weaker)",
    efficiency: 8,
    metricText: "468+ agent-h · 69.5–311.7 Mtok/solve",
    note: "Prior art already public + 2 web-lookup contamination catches; motivation for boat network egress lock.",
  },
];

const out = {
  generatedAt: new Date().toISOString(),
  sourceRepo: "kvnloo/illinois-physics-lean",
  sourceBranch: "v0",
  paperTitle: "Illinois Physics in Lean: Formal Proofs, Misconception Counterexamples & Computational Labs",
  exercises,
  godelLab: lab1,
  physlibCounterexamples,
  empiricalStrategies,
};

const outPath = path.join(docsDir, "data", "paper-data.json");
fs.writeFileSync(outPath, JSON.stringify(out, null, 2));
console.log(
  `Wrote ${outPath}: ${exercises.length} exercises, ${lab1.null_geodesic.lam.length} geodesic samples, ${physlibCounterexamples.length} Physlib counterexamples`,
);

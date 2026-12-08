# Illinois Physics in Lean

By **Kevin Rajan**. This independent v0 worksheet pairs 12 introductory physics exercises with Lean proofs and 12 concrete counterexamples to common wrong answers. It draws on University of Illinois course topics but is not official course material.

Start with the [one-page student handout](IML-HANDOUT-01.md) for exercise 01: when do equal time intervals give equal signed displacements?

**AI assistance:** The exercise statements, proofs, wrong-answer examples, and checker runner were drafted with an AI coding assistant. Lean verifies the mathematics as stated; it does not judge whether the assumptions model the physics or whether the exercise teaches the intended idea.

## Exercises

[IllinoisPhysics.lean](IllinoisPhysics.lean) contains the statements, model assumptions, and proofs. [WrongAnswers.lean](WrongAnswers.lean) gives one false answer evaluated on a concrete input for each exercise and proves its negation. The examples use real scalars in consistent units, not a formal system of physical units. The stated laws are premises, not derivations from first principles.

| No. | Course topic | Exercise | Wrong answer tested |
| --- | --- | --- | --- |
| 01 | 211 mechanics | Equal-interval displacement | Equal time is enough without constant velocity. |
| 02 | 211 mechanics | Double elapsed time from rest | The displacement doubles. |
| 03 | 211 Newton's laws | Acceleration under opposing forces | Add the unsigned force magnitudes. |
| 04 | 211 Newton's laws | Two-cart momentum-rate balance | Count both internal forces with the same sign. |
| 05 | 211 work and energy | Work as a kinetic-energy difference | Omit the factor of one half. |
| 06 | 211 work and energy | Double spring extension | The spring energy doubles. |
| 07 | 211 oscillations | Phase-independent oscillator energy | The total energy is zero at maximum extension. |
| 08 | 211 oscillations | Quadruple spring stiffness | The angular frequency quadruples. |
| 09 | 212 capacitance | Two identical capacitors in series | The capacitances add. |
| 10 | 225 special relativity | 1+1 boost preserves the interval | Omit the Lorentz factor. |
| 11 | 225 special relativity | Moving clock's proper-time square | Add the spatial term. |
| 12 | 214 quantum physics | de Broglie wavelength and momentum | Doubling momentum doubles wavelength. |

Topic sources are the public Fall 2026 Course Explorer descriptions for [PHYS 211](https://courses.illinois.edu/schedule/2026/fall/PHYS/211), [PHYS 212](https://courses.illinois.edu/schedule/2026/fall/PHYS/212), [PHYS 225](https://courses.illinois.edu/schedule/2026/fall/PHYS/225), and [PHYS 214](https://courses.illinois.edu/schedule/2026/fall/PHYS/214). PHYS 225 covers special relativity. The quantum extension belongs to PHYS 214; it is not presented as PHYS 225 content. No assignments, solutions, or other instructional materials were used.

## Run the checks

Install [Elan](https://github.com/leanprover/elan) and Git. From the repository root, run:

```sh
bash scripts/cache.sh
lake build
```

The pinned Lean toolchain and Mathlib revision are in `lean-toolchain` and `lake-manifest.json`. `lake build` checks all 12 derivations and 12 counterexample proofs with warnings treated as errors. GitHub Actions runs the same two commands; neither requires a private dependency or token.

The optional `scripts/verify.sh` runner is for maintainers who already have a compatible `leancheck` checkout. It is not part of the student build or CI and is not an untrusted-code grading service.

## Fit with Physlib

This is a worksheet with misconception cases, not a second physics library. The starting point for exercises 07–08 is Physlib's [harmonic oscillator energy development](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/ClassicalMechanics/HarmonicOscillator/Solution/Energy.lean). For 10, compare our two-coordinate calculation with [Physlib's boost action](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/Relativity/LorentzGroup/Boosts/Apply.lean). Its [one-dimensional plane waves](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/QuantumMechanics/HilbertSpaces/OneDimension/PlaneWaves.lean) give the richer setting for 12. We use the same Lean and Mathlib release but keep the student build independent of Physlib. A survey of that snapshot found related library developments in Physlib and PhyslibAlpha, but no comparable exercise set with paired wrong answers. The set does not propose adding these scalar exercises to either library.

## License

[Apache License 2.0](LICENSE).

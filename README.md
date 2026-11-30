# Illinois Physics in Lean

**Private v0 draft. AI-assisted. Human review is pending.** This independent project is not University of Illinois course material. The exercise statements, Lean proofs, wrong answers, and runner were drafted with an AI coding assistant. A passing build checks the mathematics as stated. It does not check whether an assumption is physically appropriate or a prompt teaches the intended idea.

Start with [exercise 01](IllinoisPhysics.lean) if you are reviewing for Illinois Mathematics Lab. A cart moving at constant velocity travels the same signed displacement in successive equal time intervals. Replace its position with `x(t) = t²` and compare `[0,1]` with `[1,2]`. The distances are 1 and 3. Which assumption rules out the second trajectory? Ask students to explain that before they look at the Lean proof.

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

Install [Elan](https://github.com/leanprover/elan), Git, and Python 3. Run these commands from the repository root:

```sh
bash scripts/cache.sh
lake build
```

The second command checks the 12 derivations and 12 counterexample proofs. To also run the exact `physics-agent` verifier, use an authorized checkout of [the upstream merge](https://github.com/harshmoney123/physics-agent/pull/1) at `4be76aba1f2370d06c8d647cd58ccf5fb226f3b9`:

```sh
bash scripts/verify.sh /path/to/physics-agent/prover/leancheck
```

A healthy run accepts a proof and rejects a concrete wrong answer for each exercise. Use `--case equalDisplacement` for one pair. The runner counts rejection only when Lean reaches the intended impossible goal. A missing import, failed kernel replay, or checker timeout is a test failure. It checks the actual exercise source, not a wrapper around an imported proof. Since the reference and positive candidate are the same source, matching fingerprints here do not measure proof generation or grading of arbitrary student submissions. Run only on reviewed inputs; this is not an untrusted-code grading service.

The manually dispatched GitHub Actions workflow uses the same entry point. It requires `LEANCHECK_READ_TOKEN`, a repository secret with read-only access to the private upstream checkout. The checker is not vendored. Do not add a broad account token or paste credentials into a ticket.

## Fit with Physlib

This is a worksheet with misconception cases, not a second physics library. The starting point for exercises 07–08 is Physlib's [harmonic oscillator energy development](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/ClassicalMechanics/HarmonicOscillator/Solution/Energy.lean). For 10, compare our two-coordinate calculation with [Physlib's boost action](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/Relativity/LorentzGroup/Boosts/Apply.lean). Its [one-dimensional plane waves](https://github.com/leanprover-community/physlib/blob/5945c11046b28487ea079211cfb2639eb4018a43/Physlib/QuantumMechanics/HilbertSpaces/OneDimension/PlaneWaves.lean) give the richer setting for 12. We use the same Lean and Mathlib release but keep the student build independent of Physlib. A survey of that snapshot found related library developments in Physlib and PhyslibAlpha, but no comparable exercise set with paired wrong answers. The set does not propose adding these scalar exercises to either library.

Before any sharing, a human reviewer should check the statement, premises, units, intended misconception, and proof for each exercise against the sources. Confirm the release license separately. For any future upstream change, follow [Physlib's AI policy](https://github.com/leanprover-community/physlib/blob/master/AI-POLICY.md) and [mathlib's contribution rules](https://leanprover-community.github.io/contribute/index.html#use-of-ai). Humans write all reviewer communication in their own words. No public post or contribution is part of this draft.

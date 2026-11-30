module

public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Ring
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.FieldSimp

public section

set_option warningAsError true

namespace IllinoisPhysics

/-- 01. A cart follows `x(t) = x₀ + vt` in one dimension. Show that two
successive intervals of the same duration have the same signed displacement.
The law is assumed for all real times, an idealization convenient for this exercise. -/
theorem equalDisplacement (x : ℝ → ℝ) (x₀ v t dt : ℝ)
    (motion : ∀ s, x s = x₀ + v * s) :
    x (t + dt + dt) - x (t + dt) = x (t + dt) - x t := by
  simp only [motion]
  ring

/-- 02. A cart starts from rest and obeys the constant-acceleration position
law. At twice the elapsed time its signed displacement is four times as large.
Use a common origin, one axis, and a constant signed acceleration. -/
theorem doubleTime (a t : ℝ) :
    a * (2 * t)^2 / 2 = 4 * (a * t^2 / 2) := by
  ring

/-- 03. Two collinear forces act in opposite directions on a particle with
positive mass. Given the signed Newton equation, solve for acceleration.
`fR` and `fL` are nonnegative magnitudes. -/
theorem opposingForces (m a fR fL : ℝ) (mass : 0 < m)
    (_right : 0 ≤ fR) (_left : 0 ≤ fL) (law : m * a = fR - fL) :
    a = (fR - fL) / m := by
  apply (eq_div_iff (ne_of_gt mass)).2
  simpa [mul_comm] using law

/-- 04. In an isolated two-cart system, each momentum rate equals the force on
that cart. The internal forces form a third-law pair. Show that the signed
rates add to zero. This is an instantaneous balance, not an integration theorem. -/
theorem internalPair (dpA dpB fAB fBA : ℝ)
    (onA : dpA = fBA) (onB : dpB = fAB) (pair : fBA = -fAB) :
    dpA + dpB = 0 := by
  rw [onA, onB, pair, neg_add_cancel]

/-- 05. Assume a particle of constant positive mass moves along one axis under
constant acceleration, with `v₁² - v₀² = 2 a Δx`. Compute the work `ma Δx`
as a difference of kinetic energies. The kinematic relation is a premise. -/
theorem netWork (m a dx v₀ v₁ : ℝ) (_mass : 0 < m)
    (kinematic : v₁^2 - v₀^2 = 2 * a * dx) :
    m * a * dx = m * v₁^2 / 2 - m * v₀^2 / 2 := by
  linear_combination -(m / 2) * kinematic

/-- 06. In an ideal Hooke spring, the potential energy relative to equilibrium
is `kx²/2`. If the signed extension doubles, show what happens to the energy. -/
theorem springEnergy (k x : ℝ) (_stiffness : 0 < k) :
    k * (2 * x)^2 / 2 = 4 * (k * x^2 / 2) := by
  ring

/-- 07. In an undamped mass-spring oscillator, use radians and the phase
parametrization `x = A cos θ`, `v = -Aω sin θ`. Given `mω² = k`, show that
kinetic plus elastic energy has no phase dependence. -/
theorem oscillatorEnergy (m k amplitude omega theta : ℝ)
    (_mass : 0 < m) (_stiffness : 0 < k) (law : m * omega^2 = k) :
    m * (-amplitude * omega * Real.sin theta)^2 / 2 +
      k * (amplitude * Real.cos theta)^2 / 2 = k * amplitude^2 / 2 := by
  calc
    _ = (m * omega^2) * amplitude^2 * Real.sin theta^2 / 2 +
        k * amplitude^2 * Real.cos theta^2 / 2 := by ring
    _ = k * amplitude^2 / 2 := by
      rw [law]
      linear_combination (k * amplitude^2 / 2) * Real.sin_sq_add_cos_sq theta

/-- 08. Keep the mass fixed and quadruple the spring stiffness. Use the
positive branch of the angular frequency and `mω² = k` to find the new frequency. -/
theorem oscillatorFrequency (m k old new : ℝ) (mass : 0 < m)
    (oldPos : 0 < old) (newPos : 0 < new)
    (oldLaw : m * old^2 = k) (newLaw : m * new^2 = 4 * k) :
    new = 2 * old := by
  have h : m * (new^2 - (2 * old)^2) = 0 := by
    linear_combination newLaw - 4 * oldLaw
  have square : new^2 - (2 * old)^2 = 0 :=
    (mul_eq_zero.mp h).resolve_left (ne_of_gt mass)
  have factor : (new - 2 * old) * (new + 2 * old) = 0 := by
    linear_combination square
  have pos : 0 < new + 2 * old := add_pos newPos (mul_pos (by norm_num) oldPos)
  exact sub_eq_zero.mp ((mul_eq_zero.mp factor).resolve_right (ne_of_gt pos))

/-- 09. Two identical ideal capacitors of capacitance `C > 0` are in series.
Assume nonzero equal charge and the series equivalent-capacitance equation
written without division. Find the equivalent capacitance. -/
theorem seriesCapacitors (c eqC : ℝ) (cap : 0 < c)
    (series : eqC * (c + c) = c * c) : eqC = c / 2 := by
  have h : c * (2 * eqC - c) = 0 := by
    linear_combination series
  have zero : 2 * eqC - c = 0 := (mul_eq_zero.mp h).resolve_left (ne_of_gt cap)
  linear_combination zero / 2

/-- 10. In units with `c = 1`, boost a pair of event differences along one
spatial axis with the time-positive metric convention `t² - x²`. The boost
normalization encodes the Lorentz factor. Show that the interval is invariant. -/
theorem lorentzInterval (t x beta gamma : ℝ)
    (normalization : gamma^2 * (1 - beta^2) = 1) :
    (gamma * (t - beta * x))^2 - (gamma * (x - beta * t))^2 = t^2 - x^2 := by
  linear_combination (t^2 - x^2) * normalization

/-- 11. In units with `c = 1`, two timelike events lie on an inertial clock's
path. Assume a positive coordinate time and nonzero signed spatial separation.
Show that the proper-time square `t² - x²` is strictly below `t²`. -/
theorem properTimeSquare (t x : ℝ) (_time : 0 < t) (_timelike : x^2 < t^2)
    (moving : x ≠ 0) : t^2 - x^2 < t^2 := by
  exact sub_lt_self _ (sq_pos_of_ne_zero moving)

/-- 12. In a one-dimensional matter-wave model, `p > 0` is the momentum
magnitude and `h > 0` is fixed. Show what doubling the momentum does to `λ = h/p`. -/
theorem matterWave (h p : ℝ) (_planck : 0 < h) (momentum : 0 < p) :
    h / (2 * p) = (h / p) / 2 := by
  field_simp [ne_of_gt momentum]

end IllinoisPhysics

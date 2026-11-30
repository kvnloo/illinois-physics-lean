module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.NormNum

@[expose] public section

set_option warningAsError true

namespace WrongAnswers

-- Each proposition is the wrong answer evaluated on one concrete input.
-- The paired theorem proves that the input refutes the proposed answer.

def equalDisplacement : Prop := ((2 : ℝ)^2 - 1^2) = (1^2 - 0^2)
theorem equalDisplacement_refuted : ¬ equalDisplacement := by norm_num [equalDisplacement]

def doubleTime : Prop := (1 : ℝ) * (2 * 1)^2 / 2 = 2 * (1 * 1^2 / 2)
theorem doubleTime_refuted : ¬ doubleTime := by norm_num [doubleTime]

def opposingForces : Prop := ((6 : ℝ) - 2) / 2 = (6 + 2) / 2
theorem opposingForces_refuted : ¬ opposingForces := by norm_num [opposingForces]

def internalPair : Prop := (-(3 : ℝ)) + 3 = 2 * 3
theorem internalPair_refuted : ¬ internalPair := by norm_num [internalPair]

def netWork : Prop := (2 : ℝ) * 2 * 1 = 2 * 2^2 - 2 * 0^2
theorem netWork_refuted : ¬ netWork := by norm_num [netWork]

def springEnergy : Prop := (2 : ℝ) * (2 * 1)^2 / 2 = 2 * (2 * 1^2 / 2)
theorem springEnergy_refuted : ¬ springEnergy := by norm_num [springEnergy]

def oscillatorEnergy : Prop := (0 : ℝ) + 2 * 1^2 / 2 = 0
theorem oscillatorEnergy_refuted : ¬ oscillatorEnergy := by norm_num [oscillatorEnergy]

def oscillatorFrequency : Prop := (2 : ℝ) = 4 * 1
theorem oscillatorFrequency_refuted : ¬ oscillatorFrequency := by norm_num [oscillatorFrequency]

def seriesCapacitors : Prop := (2 : ℝ) / 2 = 2 + 2
theorem seriesCapacitors_refuted : ¬ seriesCapacitors := by norm_num [seriesCapacitors]

-- β = 3/5, γ = 5/4, t = 5, x = 0. Forgetting γ changes the interval.
def lorentzInterval : Prop := ((5 : ℝ) - 3/5 * 0)^2 - (0 - 3/5 * 5)^2 = 5^2 - 0^2
theorem lorentzInterval_refuted : ¬ lorentzInterval := by norm_num [lorentzInterval]

def properTimeSquare : Prop := (2 : ℝ)^2 - 1^2 = 2^2 + 1^2
theorem properTimeSquare_refuted : ¬ properTimeSquare := by norm_num [properTimeSquare]

def matterWave : Prop := (12 : ℝ) / (2 * 3) = 2 * ((12 : ℝ) / 3)
theorem matterWave_refuted : ¬ matterWave := by norm_num [matterWave]

end WrongAnswers

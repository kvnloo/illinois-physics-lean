#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
lake exe cache get \
  Mathlib.Basic.Real.Basic \
  Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic \
  Mathlib.Tactic.Ring \
  Mathlib.Tactic.NormNum \
  Mathlib.Tactic.LinearCombination \
  Mathlib.Tactic.FieldSimp

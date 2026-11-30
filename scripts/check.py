"""Run the pinned physics-agent leancheck on the twelve teaching fixtures."""

import argparse
import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CASES = (
    "equalDisplacement", "doubleTime", "opposingForces", "internalPair",
    "netWork", "springEnergy", "oscillatorEnergy", "oscillatorFrequency",
    "seriesCapacitors", "lorentzInterval", "properTimeSquare", "matterWave",
)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("leancheck", type=Path, help="path to upstream prover/leancheck")
    parser.add_argument("--case", choices=CASES, help="run a single exercise")
    args = parser.parse_args()
    entry = args.leancheck.resolve() / "__init__.py"
    if not entry.is_file() or not entry.with_name("Check.lean").is_file():
        parser.error("expected the pinned upstream prover/leancheck directory")
    spec = importlib.util.spec_from_file_location("physics_agent_leancheck", entry)
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)

    cases = (args.case,) if args.case else CASES
    reference = (ROOT / "IllinoisPhysics.lean").read_text(encoding="utf-8")
    for name in cases:
        target = f"IllinoisPhysics.{name}"
        ok, detail, _ = checker.verify(ROOT, reference, reference, target)
        if not ok:
            raise SystemExit(f"{name}: valid proof rejected: {detail}")
        print(f"PASS {name}: {detail}", flush=True)

        wrong = (
            "module\npublic import WrongAnswers\nimport Mathlib.Tactic.NormNum\n"
            "set_option warningAsError true\n"
            f"public theorem {target} : WrongAnswers.{name} := by\n"
            f"  norm_num [WrongAnswers.{name}]\n"
        )
        ok, detail, _ = checker.verify(ROOT, wrong, reference, target)
        errors = re.findall(r"^.*?\.lean:\d+:\d+: error: (.*)$", detail, re.MULTILINE)
        if ok or not detail.startswith("compile failed:") or errors != ["unsolved goals"] or "⊢ False" not in detail:
            raise SystemExit(f"{name}: expected an unsolved False goal, got: {detail}")
        print(f"REJECT {name}: {errors[0]} (⊢ False)", flush=True)

    print(f"{len(cases)}/{len(cases)} accepted proofs and {len(cases)}/{len(cases)} rejected wrong answers")


if __name__ == "__main__":
    main()

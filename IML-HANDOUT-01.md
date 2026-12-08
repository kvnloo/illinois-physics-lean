# Exercise 01 · Equal time, equal displacement?

**Goal:** Prove a claim under a motion assumption, then test what happens when you remove that assumption. Allow 10 minutes; no Lean experience required.

## 1. Predict and prove

A cart moves along one axis with position $x(s)=x_0+vs$ at every time $s$. Here $x_0$ is the position at time zero and $v$ is a constant **signed** velocity. Compare two successive intervals of the same duration $\Delta t>0$:

| Interval | Signed displacement | Simplified value |
|---|---|---|
| $[t,t+\Delta t]$ | $x(t+\Delta t)-x(t)$ | __________ |
| $[t+\Delta t,t+2\Delta t]$ | $x(t+2\Delta t)-x(t+\Delta t)$ | __________ |

Before doing the algebra, predict whether the displacements are equal. Then substitute the position law and simplify each row. What changes if $v<0$? Remember: displacement is final position minus initial position, not distance traveled.

## 2. Wrong-answer card · Drop the assumption

> **Claim to test:** Equal-duration intervals always give equal signed displacements, even when the velocity changes.

Try $x(s)=s^2$, with $t=0$ and $\Delta t=1$. Compute $x(0)$, $x(1)$, and $x(2)$, then compare the displacements on $[0,1]$ and $[1,2]$. Why does this example refute the claim on the card but not the theorem in part 1?

## 3. Read the Lean check

In [Illinois Physics in Lean](https://github.com/kvnloo/illinois-physics-lean), find `IllinoisPhysics.equalDisplacement` in `IllinoisPhysics.lean`. The hypothesis `motion` supplies the position law at every time. `simp only [motion]` substitutes the law, and `ring` checks the remaining algebra. Lean allows any real `dt` for this identity; positive `dt` is how we interpret it as a time interval here.

Now find `WrongAnswers.equalDisplacement_refuted` in `WrongAnswers.lean`. It proves that the numerical equality on the card is false. One counterexample is enough to refute an “always” claim.

**Self-check (after trying):** The two expressions in part 1 both simplify to $v\Delta t$, negative if $v<0$. In part 2 the first displacement is $1$ and the second is $3$. The position law $s^2$ does not have constant velocity, so it never satisfies the theorem’s `motion` hypothesis.

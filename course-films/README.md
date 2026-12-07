# course-films

Five deterministic fframes films (1920x1080, 30 fps) that teach the 12 Lean exercises in `IllinoisPhysics.lean`.

| film | content | length |
|---|---|---|
| 0 the physics path | the method (Predict, Watch, Prove, Break it), route, how to watch | 59 s |
| 1 motion & force | Q1-Q4 | 56 s |
| 2 energy & oscillation | Q5-Q8 | 56 s |
| 3 fields, light & quanta | Q9-Q12 | 56 s |
| 4 where proofs break | Godel time-loop lab + 3 Physlib counterexamples | 60 s |

Every on-screen number is asserted against `data/paper-data.json` at startup (`src/data.rs`).

    ./build.sh            # cargo build (no Lean/lake involved); cache in ~/.hermes/profiles/director/cache/film-build-t_c43d9a6e
    ./render.sh [path ch1 ch2 ch3 break]   # ffv1 master -> H.264 + licence-clean track -> $OUT (default ~/workspace/assets/physics-course-films)

Look: void black, drifting stars, grain, a Gargantua-style hole, ripple rings. Open in Ripple:
`bin/ripple-review <session> --assets physics-course=~/workspace/assets/physics-course-films`, then `/?mode=desk&board=physics-course`.

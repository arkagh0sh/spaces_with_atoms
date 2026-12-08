# Referee check of Chapter 3, "The proof" (ramsey-parts/ch3.tex)

Referee: the adversarial referee of Chapter 3. This file is the log of the
check. Section 0 is the table of verdicts. The later sections give the
details. The file is updated while the check runs; a section marked
"(in progress)" is not finished.

## 0. Table of the items of the chapter (in progress)

Verdicts: "correct" = checked, no change; "repaired" = a defect was found
and repaired in ch3.tex; "open" = not repaired.

| Item | Kind | Verdict | What was checked / changed |
|---|---|---|---|
| (table filled in at the end of the check) | | | |

## 1. Method

1. Fidelity: the carried-over items were compared with the seed
   (scratchpad rls-seed/ch3-seed.tex, the verbatim source blocks of
   experiment.tex) with diff and by reading.
2. New text: every new example was recomputed by hand; the writer's
   program doc16_ch3_examples.rs was read and run (it passes).
3. Self-containedness: the references of ch3.tex were listed with grep and
   compared with the labels of the outline and of ch1.tex, ch2.tex,
   ch4.tex.
4. House style: the rules were checked one by one.
5. LaTeX: compiled with only-ch3.tex (twice) and with main.tex.

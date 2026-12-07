# Check of 15c (EPPA over the rationals: exact computations)

Status of this file: run 1, in progress. The checker reads the report `proof/15c-eppa-rationals-computations.md` and the program `experiments/local-coefficients/examples/eppaq15c_tests.rs`.

## 0. Verdicts

(in progress)

Progress notes (run 1):
- E1, E2, E3, E4, E5, E6, E14: every step checked; no error so far.
- E12: Example 2.1 and Observation 2.2.2 checked by hand. Overclaim in the last sentence of Remark 2.3 (to repair).
- Reproducibility: the cog commands in the tables omit the option `cogside=both` that the runs used (the script summ.py removes it). For d = 1 and d = 3 the printed counts need this option.
- Self-test rerun: ALL PASS.

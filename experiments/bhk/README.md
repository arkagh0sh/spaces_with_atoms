# Tests for the proofs on the BHK structure T

These scripts test lemmas of `proof/12a-bhk-acc.md` to `proof/12d-bhk-fl-even.md` on small cases. They are evidence, not proofs. The summary of the work is `proof/12-bhk.md`.

The scripts need Python 3 and no packages. Run each command in the folder of its script.

| Folder | Tests | Command | Expected result |
|---|---|---|---|
| `acc/` | 12a, Lemmas 2.4 and 2.5 | `python3 check_factor.py big` | `ALL OK` |
| | 12a, Lemmas 2.7 and 2.8 | `python3 check_poset.py` (3 min) | `ALL OK` |
| | 12a, Lemmas 4.2 and 4.3 | `python3 check_nice.py 1` (8 min) | `ALL OK` |
| | 12a, Lemma 2.9 | `python3 check_gen.py 3 3000` | `ALL OK` |
| | control: wrong maps | `python3 neg_control_gen.py` | 500 of 500 rejected |
| `one-tree/` | 12b, Theorem 3.5, Step 2 | `python3 -I fdm_check.py 1 300` | 0 mismatches |
| `fl-odd/` | 12c, Corollary 3.3 and Lemma 7.1 | `python3 -I mixedgen.py r2b2 BR 1500 13` | `'bad': 0` |
| | control: a fixed order | `python3 -I mixedgen.py r2b2 BRfixrev 1500 13` | `'bad': 20` |
| | 12c, §10.2, explicit vectors | `python3 ex21_engine.py`, `ex21_blue.py`, `ex_blue.py` | see 12c, §10.2 |
| `fl-even/` | 12d, Lemmas 2.1, 2.3 and 2.4 over F_2 | `python3 test_moves.py 5 2 3000 1` | 0 failures |
| | control: the same over F_3 | `python3 test_moves.py 5 3 1000 1` | failures at the flip that needs characteristic 2 |
| | 12d, input (C3) | `python3 isolation_test.py 2000 11 2` | `'ok': 2000` |

`sh run_all.sh` in `fl-odd/` runs all tests of 12c. It writes its output to files `out_*.txt` in that folder.

The other scripts of the work (lengths, lower bounds, searches) are in `proof/12-bhk-archive.tar.gz`.

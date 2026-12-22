#!/bin/sh
# All runs of mixedgen.py and bluepos.py for the report thm51 (round 5). Run from this directory: sh run_all.sh
# The runs are deterministic (fixed seeds). In the session the groups were run in parallel.
set -e
for o in BR RB BRfix BRfixrev RBfix RBfixrev BRall BRu; do python3 -I mixedgen.py r3b1 $o 3000 11; done > out_r3b1.txt
for o in BR RB BRfix BRfixrev RBfix BRall BRu; do python3 -I mixedgen.py r2b3 $o 1500 12; done > out_r2b3.txt
for o in BR RB BRfix BRfixrev; do python3 -I mixedgen.py r2b2 $o 1500 13; done > out_r2b2.txt
for o in BR RB BRfix BRfixrev; do python3 -I mixedgen.py r3b2 $o 1500 14; done > out_r3b2.txt
for o in BR BRfix BRfixrev; do python3 -I mixedgen.py r3b0 $o 2000 15; python3 -I mixedgen.py r2b0 $o 2000 16; done > out_red_only.txt
for o in BR BRfix BRfixrev; do python3 -I mixedgen.py r3b1 $o 600 17 2; python3 -I mixedgen.py r2b3 $o 300 18 2; done > out_words2.txt
for o in BR RB BRfix BRfixrev RBfix; do python3 -I mixedgen.py r4b1 $o 800 41; done > out_r4b1.txt
for o in BR BRfix BRfixrev; do python3 -I mixedgen.py r4b0 $o 1500 42; done > out_r4b0.txt
for o in BRfixB BRfixR; do python3 -I mixedgen.py r2b3 $o 1500 12; python3 -I mixedgen.py r2b2 $o 1500 13; done > out_phasefix.txt
for o in BR RB BRfix BRfixrev; do python3 bluepos.py $o 600 31; done > out_bluepos.txt
python3 ex21_engine.py > out_examples.txt
python3 ex21_blue.py >> out_examples.txt
python3 ex_blue.py >> out_examples.txt

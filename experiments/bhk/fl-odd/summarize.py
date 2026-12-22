"""Print a markdown table from the out_*.txt files of mixedgen.py. Usage: python3 -I summarize.py FILE..."""
import ast
import sys

print('| shape | order | vectors | ok | bad | zero | noterms | foreign_survived | levelmap_fail | mismatch | mixed kinds | red signed | blue signed | foreign states in u |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
for fn in sys.argv[1:]:
    lines = [l.strip() for l in open(fn) if l.strip()]
    head = None
    for l in lines:
        if l.startswith('{'):
            d = ast.literal_eval(l)
            w = head.split()
            n = sum(d.get(k, 0) for k in ('ok', 'bad', 'zero', 'skip', 'noterms'))
            me = w[w.index('maxextra') + 1] if 'maxextra' in w else '1'
            shape = w[0] + (' (2 extra letters)' if me == '2' else '')
            print('| %s | %s | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d |' % (
                shape, w[1], n, d['ok'], d['bad'], d['zero'], d['noterms'], d['foreign_survived'], d['levelmap_fail'],
                d['mismatch_kind_terms'], d.get('mixedkinds', 0), d.get('redsign', 0), d.get('bluesign', 0), d.get('foreign_in_u', 0)))
        elif l.startswith('r') and 'trials' in l:
            head = l

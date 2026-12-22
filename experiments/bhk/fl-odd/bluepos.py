"""Shape r2b3 of mixedgen.py restricted to the layers where the third blue coordinate (blue split q') has a blue gap
position (p' < n < q') or a blue signed position (n = p'). Round 5, thm51.
Usage (from this directory, it imports mixedgen): python3 bluepos.py ORDER TRIALS SEED [gap|signed|both]
"""
import random
import sys

import mixedgen as mg


def main():
    order, trials, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    want = sys.argv[4] if len(sys.argv) > 4 else 'both'
    shape = 'r2b3'
    rng = random.Random(seed)
    stats = {'ok': 0, 'bad': 0, 'zero': 0, 'skip': 0, 'foreign_survived': 0, 'noterms': 0, 'levelmap_fail': 0,
             'mismatch_kind_terms': 0, 'pos_gap': 0, 'pos_signed': 0, 'blue3_sign_step': 0}
    done = 0
    while done < trials:
        par = mg.rand_params(rng, shape)
        par = mg.bias_template(rng, shape, par)
        st = mg.make_state(rng, shape, par, 0)
        if st is None:
            continue
        pb = min(mg.blue_split_values(st))
        n3 = mg.blue_keys(st)[2]
        cls = 'gap' if n3 > pb else ('signed' if n3 == pb else 'deep')
        if cls == 'deep' or (want != 'both' and cls != want):
            continue
        done += 1
        beta = mg.typ(st)
        u = {}
        k = rng.randint(3, 8)
        tries = 0
        while len(u) < k and tries < 3000:
            tries += 1
            p2 = mg.monotone_resample(rng, shape, par) if rng.random() < 0.8 else mg.perturb(rng, shape, par)
            if p2 is None:
                continue
            s = mg.make_state(rng, shape, p2, 1)
            if s is None or mg.typ(s) != beta:
                continue
            mg.add(u, s, rng.choice([-2, -1, 1, 2, 3]))
        if len(u) < 2:
            stats['skip'] += 1
            continue
        stats['pos_' + cls] += 1
        ops, target, s0, status = mg.isolate(u, beta, order, rng)
        if status != 'done':
            stats[status] += 1
            continue
        for (ph, bl), (pi, kind, key, t) in target.items():
            if ph == 'b' and bl[1] == max(mg.blue_split_values(st)) and kind == 'signed':
                stats['blue3_sign_step'] += 1
        uex, uexs = mg.exact_parts(u, target, s0)
        rest = {s: c for s, c in u.items() if s not in uex}
        mis = {s: c for s, c in uex.items() if s not in uexs}
        if mis:
            stats['mismatch_kind_terms'] += 1
        r1 = mg.apply_ops(ops, rest, beta)
        r2 = mg.apply_ops(ops, mis, beta)
        r3 = mg.apply_ops(ops, uexs, beta)
        if r1 or r2:
            stats['bad'] += 1
        elif not r3:
            stats['zero'] += 1
        else:
            stats['ok'] += 1
            if not mg.level_map_ok(uexs, target):
                stats['levelmap_fail'] += 1
    print('r2b3 blue positions', want, order, trials, seed, stats)


if __name__ == '__main__':
    main()

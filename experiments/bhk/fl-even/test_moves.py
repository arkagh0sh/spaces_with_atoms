#!/usr/bin/env python3
"""Window test (standard basis, all flips with all prefixes / suffixes) of
the moves of abeven.md section 2, with several blue leaves.

Cases (a, b, c, move):
  Rq   : a=2, b=2, c=0  red key M_1 = blue split q      (Lemma 2.1, new)
  Rq1  : a=1, b=2, c=0  red key M = blue split q        (Lemma 2.1, new)
  Rl   : a=2, b=2, c=1  red key M_1 = marker l          (Lemma 2.1)
  Rp1  : a=2, b=1, c=0  ... (no red level above p: skipped)
  Bp   : a=2, b=2, c=0  blue key n_1 = red split p      (Lemma 2.3, new)
  Bp1  : a=2, b=1, c=0  blue key n = red split p        (Lemma 2.3 = x2yeven 3.4)
  Bl   : a=2, b=2, c=1  blue key n_1 = marker l         (Lemma 2.3)
  P    : a=2, b=2, c=0  some M_j = n_i, no key at a level (Lemma 2.4)
  P1   : a=1, b=2, c=0  same                            (Lemma 2.4)
For R and B two tests: step2 (L ~ L-flat) and step3 (factors of L-flat ~
layers). For every state and flip the monotonicity of Lemma 1.1 is checked.

Usage: python3 test_moves.py N P K [seed] [cases]
  P = 2: the claim; P = 3: control (R and B must fail, P must pass).
  K = maximal number of states per case (random sample if more).
"""
import sys
import random
import model as M


def level_value(state, name):
    for nm, v in M.levels(state):
        if nm == name:
            return v
    return None


def build(a, b, c):
    reds = M.red_states(a)
    blues = M.blue_states(b)
    marks = [()] if c == 0 else [(l,) for l in range(M.N)]
    return reds, blues, marks


def candidates(a, b, c, cond, K, rng):
    reds, blues, marks = build(a, b, c)
    out = []
    seen = 0
    for rs in reds:
        for bs in blues:
            for mk in marks:
                st = (rs[0], rs[1], bs[0], bs[1], mk)
                if cond(st):
                    seen += 1
                    if len(out) < K:
                        out.append(st)
                    else:
                        r = rng.randrange(seen)
                        if r < K:
                            out[r] = st
    return out, seen


def proj(vec, d):
    return {k: v for k, v in vec.items() if M.data(k) == d}


def act(fl, col, st):
    return M.act_red(fl, st) if col == 'r' else M.act_blue(fl, st)


def mapvec(vec, f):
    out = {}
    for k, v in vec.items():
        kk = f(k)
        out[kk] = (out.get(kk, 0) + v) % M.P
    return {k: v for k, v in out.items() if v}


# ----------------------------------------------------------------- moves
def red_to_ball(j, lam):
    def f(st):
        rs, rc, bs, bc, mk = st
        E = rc[j][1]
        rc = list(rc)
        rc[j] = ('B', lam, E - {lam})
        return (rs, tuple(rc), bs, bc, mk)
    return f


def red_ball_to_word(j):
    def f(st):
        rs, rc, bs, bc, mk = st
        rc = list(rc)
        rc[j] = ('W', rc[j][2])
        return (rs, tuple(rc), bs, bc, mk)
    return f


def blue_to_ball(i, lam):
    def f(st):
        rs, rc, bs, bc, mk = st
        E = bc[i][1]
        bc = list(bc)
        bc[i] = ('B', lam, E - {lam})
        return (rs, rc, bs, tuple(bc), mk)
    return f


def blue_ball_to_word(i):
    def f(st):
        rs, rc, bs, bc, mk = st
        bc = list(bc)
        bc[i] = ('W', bc[i][2])
        return (rs, rc, bs, tuple(bc), mk)
    return f


def run_recursion(states, colour, j, lamname, flips, stats):
    """colour 'r': red coordinate j at level lamname; 'b': blue coordinate."""
    for s in states:
        lam = level_value(s, lamname)
        th = red_to_ball(j, lam) if colour == 'r' else blue_to_ball(j, lam)
        thw = red_ball_to_word(j) if colour == 'r' else blue_ball_to_word(j)
        ts = th(s)
        ds = M.data(s)
        dts = M.data(ts)
        coord = ts[1][j] if colour == 'r' else ts[3][j]
        do3 = bool(coord[2])
        if do3:
            w = thw(ts)          # the state of the layer L(.., beta')
            dw = M.data(w)
        for col, fl in flips:
            gs = act(fl, col, s)
            for t in gs:
                stats['mono_tests'] += 1
                if not M.geq(M.data(t), ds):
                    stats['mono_bad'] += 1
            left = mapvec(proj(gs, ds), th)
            right = proj(act(fl, col, ts), dts)
            stats['step2_tests'] += 1
            if left != right:
                stats['step2_bad'] += 1
            if do3:
                gts = act(fl, col, ts)
                l3 = {}
                for t, v in gts.items():
                    tw = thw(t)
                    c2 = t[1][j] if colour == 'r' else t[3][j]
                    if c2[2] and M.data(tw) == dw:
                        l3[tw] = (l3.get(tw, 0) + v) % M.P
                l3 = {k: v for k, v in l3.items() if v}
                r3 = proj(act(fl, col, w), dw)
                stats['step3_tests'] += 1
                if l3 != r3:
                    stats['step3_bad'] += 1


def run_promotion(states, flips, stats):
    for s in states:
        rk, bk = M.keys(s)
        k = None
        for i, v in rk:
            for i2, w in bk:
                if v == w:
                    k = v
        th = lambda st: (st[0], st[1], st[2], st[3], st[4] + (k,))
        ts = th(s)
        ds = M.data(s)
        dts = M.data(ts)
        for col, fl in flips:
            gs = act(fl, col, s)
            for t in gs:
                stats['mono_tests'] += 1
                if not M.geq(M.data(t), ds):
                    stats['mono_bad'] += 1
            left = mapvec(proj(gs, ds), th)
            right = proj(act(fl, col, ts), dts)
            stats['prom_tests'] += 1
            if left != right:
                stats['prom_bad'] += 1


def key_at_level(st):
    rk, bk = M.keys(st)
    lv = [v for _, v in M.levels(st)]
    return any(v in lv for _, v in rk) or any(v in lv for _, v in bk)


def has_rb(st):
    rk, bk = M.keys(st)
    return any(v == w for _, v in rk for _, w in bk)


def red_key(st, j):
    return max(st[1][j][1])


def blue_key(st, i):
    return min(st[3][i][1])


CASES = {
    'Rq':  (2, 2, 0, 'r', 0, 'q', lambda s: red_key(s, 0) == s[2][0]),
    'Rq1': (1, 2, 0, 'r', 0, 'q', lambda s: red_key(s, 0) == s[2][0]),
    'Rl':  (2, 2, 1, 'r', 0, 'l0', lambda s: red_key(s, 0) == s[4][0]),
    'Bp':  (2, 2, 0, 'b', 0, 'p', lambda s: blue_key(s, 0) == s[0][0]),
    'Bp1': (2, 1, 0, 'b', 0, 'p', lambda s: blue_key(s, 0) == s[0][0]),
    'Bl':  (2, 2, 1, 'b', 0, 'l0', lambda s: blue_key(s, 0) == s[4][0]),
    'P':   (2, 2, 0, 'P', None, None, lambda s: has_rb(s) and not key_at_level(s)),
    'P1':  (1, 2, 0, 'P', None, None, lambda s: has_rb(s) and not key_at_level(s)),
}


def main():
    n = int(sys.argv[1])
    p = int(sys.argv[2])
    K = int(sys.argv[3])
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    names = sys.argv[5].split(',') if len(sys.argv) > 5 else list(CASES)
    M.setup(n, p)
    rng = random.Random(seed)
    flips = [('r', f) for f in M.red_flips()] + [('b', f) for f in M.blue_flips()]
    for nm in names:
        a, b, c, mv, j, lamname, cond = CASES[nm]
        states, seen = candidates(a, b, c, cond, K, rng)
        stats = dict(mono_tests=0, mono_bad=0, step2_tests=0, step2_bad=0,
                     step3_tests=0, step3_bad=0, prom_tests=0, prom_bad=0)
        if mv == 'P':
            run_promotion(states, flips, stats)
        else:
            run_recursion(states, mv, j, lamname, flips, stats)
        # how many states have two blue keys / two red keys at the coincidence
        extra = ''
        if mv == 'P':
            multi = 0
            for s in states:
                rk, bk = M.keys(s)
                vals = [v for _, v in rk] + [w for _, w in bk]
                if any(vals.count(x) >= 3 for x in vals):
                    multi += 1
            extra = ', states with >= 3 keys at one level: %d' % multi
        print('N=%d P=%d case %-4s: states %d (of %d), flips %d, %s%s'
              % (n, p, nm, len(states), seen, len(flips),
                 ', '.join('%s %d' % (k, v) for k, v in stats.items() if v or k.endswith('bad')),
                 extra))
        sys.stdout.flush()


if __name__ == '__main__':
    main()

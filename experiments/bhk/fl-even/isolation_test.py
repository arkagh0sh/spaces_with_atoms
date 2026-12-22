#!/usr/bin/env python3
"""Exact test over F_P of the twin isolation in alone layers of N_2
(a = b = 2, c = 0): the claim C10 of fpmix (CONFIRMED in V1) that abeven.md
uses as (C3), here in characteristic 2.

Window {0, ..., N-1}; states use the levels 5, 10, 15, 20, 25; red twins lie at M + 1 or M + 2
and blue twins at N - 1 or N - 2, so that no twin meets a level or another twin.
u = random combination of states of one alone layer, on the Gamma-orbit of
a red skeleton and a blue skeleton, plus states on foreign skeleta (same
layer data). Blue phase: minfirst, twin at N_key - 1 with the suffix of the
ball and a maximal word. Red phase: maxfirst, twin at M + 1 with the prefix
of the ball and a maximal word. Test: P(u - u_exact) = 0 and P(u_exact) != 0,
where u_exact is the part of u at the isolated words.

Usage: python3 isolation_test.py TRIALS SEED [P]
"""
import sys
import random
import model as M

STEP = 5
NW = 27
EVEN = [x for x in range(STEP, NW) if x % STEP == 0]


def rnd_subset(rng, pool, nonempty=True):
    while True:
        S = frozenset(x for x in pool if rng.random() < 0.45)
        if S or not nonempty:
            return S


def add(vec, st, c):
    v = (vec.get(st, 0) + c) % M.P
    if v:
        vec[st] = v
    else:
        vec.pop(st, None)


def apply_op(fl, col, vec, layer_data):
    """(g - 1) vec, projected to the layer."""
    out = {}
    for st, c in vec.items():
        img = M.act_red(fl, st) if col == 'r' else M.act_blue(fl, st)
        for t, v in img.items():
            if M.data(t) == layer_data:
                add(out, t, c * v)
        add(out, st, -c)
    return out


def red_ball_coord(st, ball_bit):
    """index of the red coordinate whose fibre ball has the bit ball_bit."""
    return 0 if st[0][2] == ball_bit else 1


def blue_ball_coord(st, ball_bit):
    return 0 if st[2][2] == ball_bit else 1


def maximal(words):
    return [w for w in words if not any(w < v for v in words)]


def trial(rng):
    p = rng.choice([5, 10])
    q = rng.choice([x for x in EVEN if x > p + STEP])
    pre = rnd_subset(rng, [x for x in range(STEP, p) if x % STEP == 0], nonempty=False)
    suf = rnd_subset(rng, [x for x in range(q + 1, NW) if x % STEP == 0], nonempty=False)
    b0, c0 = rng.randint(0, 1), rng.randint(0, 1)
    rpool = [x for x in EVEN if x > p]
    bpool = [x for x in EVEN if x < q]

    def rand_state(rbit, cbit, pre_=pre, suf_=suf):
        return ((p, pre_, rbit), (('W', rnd_subset(rng, rpool)), ('W', rnd_subset(rng, rpool))),
                (q, suf_, cbit), (('W', rnd_subset(rng, bpool)), ('W', rnd_subset(rng, bpool))), ())

    def alone(st):
        rk, bk = M.keys(st)
        lv = [v for _, v in M.levels(st)]
        return not any(v in lv for _, v in rk + bk) and not any(v == w for _, v in rk for _, w in bk)
    for _ in range(200):
        s = rand_state(b0, c0)
        if alone(s):
            break
    else:
        return None
    D = M.data(s)
    u = {}
    add(u, s, 1 + rng.randrange(M.P - 1))
    tries = 0
    while len(u) < 6 and tries < 20000:
        tries += 1
        rb, cb = rng.randint(0, 1), rng.randint(0, 1)
        st = rand_state(rb, cb)
        if M.data(st) == D:
            add(u, st, rng.randrange(M.P))
    # foreign skeleta (same layer data): another prefix or another suffix
    foreign = 0
    for _ in range(2000):
        if foreign >= 2:
            break
        pre2 = rnd_subset(rng, [x for x in range(STEP, p) if x % STEP == 0], nonempty=False)
        suf2 = rnd_subset(rng, [x for x in range(q + 1, NW) if x % STEP == 0], nonempty=False)
        if pre2 == pre and suf2 == suf:
            continue
        st = rand_state(rng.randint(0, 1), rng.randint(0, 1), pre2, suf2)
        if M.data(st) == D:
            add(u, st, 1)
            foreign += 1
    # isolation
    vec = dict(u)
    ops = []
    chosen = {}
    used = set()
    # blue phase: minfirst over the blue balls (bits c0, 1 - c0)
    todo = [c0, 1 - c0]
    while todo:
        best = None
        for cb in todo:
            terms = [st for st in vec if st[0][1] == pre and st[2][1] == suf]
            if not terms:
                return 'empty'
            vals = [min(st[3][blue_ball_coord(st, cb)][1]) for st in terms]
            mn = min(vals)
            if best is None or mn < best[0]:
                best = (mn, cb)
        Nk, cb = best
        terms = [st for st in vec if st[0][1] == pre and st[2][1] == suf]
        words = [st[3][blue_ball_coord(st, cb)][1] for st in terms]
        words = [w for w in words if min(w) == Nk]
        E0 = sorted(maximal(list(set(words))), key=sorted)[0]
        ball_suffix = suf | ({q} if cb == 1 else frozenset())
        t = Nk - 1 if (Nk - 1) not in used else Nk - 2
        used.add(t)
        fl = (t, frozenset(ball_suffix | E0))
        vec = apply_op(fl, 'b', vec, D)
        ops.append(('b', fl))
        chosen[('b', cb)] = E0
        todo.remove(cb)
    todo = [b0, 1 - b0]
    while todo:
        best = None
        for rb in todo:
            terms = [st for st in vec if st[0][1] == pre and st[2][1] == suf]
            if not terms:
                return 'empty'
            mx = max(max(st[1][red_ball_coord(st, rb)][1]) for st in terms)
            if best is None or mx > best[0]:
                best = (mx, rb)
        Mk, rb = best
        terms = [st for st in vec if st[0][1] == pre and st[2][1] == suf]
        words = [st[1][red_ball_coord(st, rb)][1] for st in terms]
        words = [w for w in words if max(w) == Mk]
        pi = sorted(maximal(list(set(words))), key=sorted)[0]
        ball_prefix = pre | ({p} if rb == 1 else frozenset())
        t = Mk + 1 if (Mk + 1) not in used else Mk + 2
        used.add(t)
        fl = (t, frozenset(ball_prefix | pi))
        vec = apply_op(fl, 'r', vec, D)
        ops.append(('r', fl))
        chosen[('r', rb)] = pi
        todo.remove(rb)
    # exact part of u
    def is_exact(st):
        if st[0][1] != pre or st[2][1] != suf:
            return False
        for rb in (0, 1):
            if st[1][red_ball_coord(st, rb)][1] != chosen[('r', rb)]:
                return False
        for cb in (0, 1):
            if st[3][blue_ball_coord(st, cb)][1] != chosen[('b', cb)]:
                return False
        return True
    ue = {st: c for st, c in u.items() if is_exact(st)}
    ur = {st: c for st, c in u.items() if not is_exact(st)}

    def P_of(v):
        for col, fl in ops:
            v = apply_op(fl, col, v, D)
        return v
    a = P_of(ur)
    b = P_of(ue)
    return 'ok' if (not a and b) else ('bad_rest' if a else 'bad_zero')


def main():
    T = int(sys.argv[1])
    seed = int(sys.argv[2])
    P = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    M.setup(NW, P)
    rng = random.Random(seed)
    res = {}
    for _ in range(T):
        r = trial(rng)
        res[r] = res.get(r, 0) + 1
    print('N=%d P=%d trials %d: %s' % (NW, P, T, res))


if __name__ == '__main__':
    main()

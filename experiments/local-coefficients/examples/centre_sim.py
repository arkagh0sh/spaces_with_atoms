# Simulation of the centre method (proof/07-G1-binary.md).
# It builds random configurations in a class of finite binary structures
# determined by triples, chooses a centre w, runs the reconfiguration of the
# report, and checks every step:
#   - local consistency (all triangles {y', b, w}, b in S u P(y));
#   - a twin step: a twin type tau0 with {y, y', w} in the age;
#   - realisation: y' is extended greedily to all current points;
#   - at the end: w has the target types to all atoms at positions != i.
# It tests the combinatorics only, not the linear algebra.
import random, itertools, sys

# ---------------------------------------------------------------- components
class Metric:
    """symmetric distances 1..delta; optional bound on the perimeter"""
    def __init__(self, delta, perim=None):
        self.delta, self.perim = delta, perim
        self.types = list(range(1, delta + 1))
        self.name = "metric%d%s" % (delta, "" if perim is None else "p%d" % perim)
    def rev(self, t): return t
    def tri(self, a, b, c):  # a = t(x,y), b = t(y,z), c = t(x,z)
        if not (a <= b + c and b <= a + c and c <= a + b): return False
        if self.perim is not None and a + b + c > self.perim: return False
        return True

class Order:
    """t(x,y) = 1 if x < y, -1 if x > y"""
    name = "order"
    types = [1, -1]
    def rev(self, t): return -t
    def tri(self, a, b, c):
        return not ((a == 1 and b == 1 and c == -1) or (a == -1 and b == -1 and c == 1))

class Poset:
    """t(x,y) = 1 if x < y in P, -1 if y < x, 0 if incomparable"""
    name = "poset"
    types = [1, 0, -1]
    def rev(self, t): return -t
    def tri(self, a, b, c):
        # relation on x,y,z: R(u,v) for u before v
        rel = {('x','y'): a, ('y','z'): b, ('x','z'): c}
        def R(u, v):
            if (u, v) in rel: return rel[(u, v)] == 1
            return rel[(v, u)] == -1
        pts = 'xyz'
        for u, v, w in itertools.permutations(pts, 3):
            if R(u, v) and R(v, w) and not R(u, w): return False
        return True

class LinPoset:
    """a poset with a linear extension: t = (l, p)"""
    name = "linposet"
    types = [(1, 1), (1, 0), (-1, 0), (-1, -1)]
    def rev(self, t): return (-t[0], -t[1])
    def tri(self, a, b, c):
        return Order().tri(a[0], b[0], c[0]) and Poset().tri(a[1], b[1], c[1])

class Graph:
    name = "graph"
    types = [0, 1]
    def rev(self, t): return t
    def tri(self, a, b, c): return True

class Product:
    def __init__(self, comps):
        self.comps = comps
        self.types = list(itertools.product(*[c.types for c in comps]))
        self.name = "*".join(c.name for c in comps)
    def rev(self, t): return tuple(c.rev(x) for c, x in zip(self.comps, t))
    def tri(self, a, b, c):
        return all(k.tri(x, y, z) for k, x, y, z in zip(self.comps, a, b, c))

def twin_types(K):
    """types tau of (u,v) such that every point c with the same type to u
    and v gives a triangle of the age"""
    res = []
    for tau in K.types:
        ok = True
        for rho in K.types:  # rho = t(c, u) = t(c, v)
            # triangle (c, u, v): t(c,u) = rho, t(u,v) = tau, t(c,v) = rho
            if not K.tri(rho, tau, rho): ok = False; break
        if ok: res.append(tau)
    return res

# ---------------------------------------------------------------- structures
class Struct:
    def __init__(self, K):
        self.K, self.T, self.pts = K, {}, []
    def get(self, u, v): return self.T[(u, v)]
    def set(self, u, v, t):
        self.T[(u, v)] = t; self.T[(v, u)] = self.K.rev(t)
    def consistent_new(self, x, assigned):
        """assigned: dict point -> type of (x, point); all triangles with x"""
        K = self.K
        items = list(assigned.items())
        for (b, tb), (c, tc) in itertools.combinations(items, 2):
            # triangle (b, x, c): t(b,x) = rev(tb), t(x,c) = tc, t(b,c)
            if not K.tri(K.rev(tb), tc, self.get(b, c)): return False
        return True
    def extend_greedy(self, x, fixed, others, rng):
        """types of x to `fixed` are given; choose types to `others`"""
        assigned = dict(fixed)
        if not self.consistent_new(x, assigned): return None
        for o in others:
            choices = self.K.types[:]
            rng.shuffle(choices)
            for t in choices:
                ok = all(self.K.tri(self.K.rev(t), assigned[b], self.get(o, b))
                         for b in assigned)
                # triangle (o, x, b): t(o,x) = rev(t), t(x,b) = assigned[b], t(o,b)
                if ok:
                    assigned[o] = t; break
            else:
                return None
        return assigned
    def add(self, x, assigned):
        self.pts.append(x)
        for b, t in assigned.items(): self.set(x, b, t)
    def check_all(self, pts):
        K = self.K
        for a, b, c in itertools.combinations(pts, 3):
            if not K.tri(self.get(a, b), self.get(b, c), self.get(a, c)): return False
        return True

# ---------------------------------------------------------------- instances
def random_sigma(K, mainorder, nS, m, rng):
    """a structure on S u positions; if mainorder is an index, that component
    is a linear order in which the positions are increasing"""
    for _ in range(1000):
        st = Struct(K)
        S = [('s', k) for k in range(nS)]
        P = [('p', j) for j in range(m)]
        # main order: a random interleaving, positions increasing
        if mainorder is not None:
            seq = S + P
            rng.shuffle(seq)
            ps = [x for x in seq if x[0] == 'p']
            ps_sorted = sorted(ps, key=lambda x: x[1])
            it = iter(ps_sorted)
            seq = [next(it) if x[0] == 'p' else x for x in seq]
            rank = {x: r for r, x in enumerate(seq)}
        ok = True
        for x in S + P:
            fixed = {}
            others = list(st.pts)
            if mainorder is not None:
                # restrict choices: the main order component is prescribed
                assigned = {}
                for o in others:
                    want = 1 if rank[x] < rank[o] else -1
                    cands = [t for t in K.types if t[mainorder] == want]
                    rng.shuffle(cands)
                    for t in cands:
                        if all(K.tri(K.rev(t), assigned[b], st.get(o, b)) for b in assigned):
                            assigned[o] = t; break
                    else:
                        ok = False; break
                if not ok: break
            else:
                assigned = st.extend_greedy(x, {}, others, rng)
                if assigned is None: ok = False; break
            st.add(x, assigned)
        if ok: return st, S, P
    raise RuntimeError("no sigma")

def random_config(K, mainorder, nS, m, ntup, reuse, rng):
    sig, S, P = random_sigma(K, mainorder, nS, m, rng)
    for _ in range(200):
        # tuples
        atoms_at = [[] for _ in range(m)]
        tuples = set()
        cnt = 0
        for _ in range(ntup):
            tup = []
            for j in range(m):
                if atoms_at[j] and rng.random() < reuse:
                    tup.append(rng.choice(atoms_at[j]))
                else:
                    a = ('a', cnt); cnt += 1
                    atoms_at[j].append(a); tup.append(a)
            tuples.add(tuple(tup))
        pos = {}
        for j in range(m):
            for a in atoms_at[j]: pos[a] = j
        partners = {a: set() for a in pos}
        for tup in tuples:
            for a, b in itertools.combinations(tup, 2):
                partners[a].add(b); partners[b].add(a)
        st = Struct(K)
        for x in S:
            st.pts.append(x)
        for x, y in itertools.combinations(S, 2): st.set(x, y, sig.get(x, y))
        atoms = list(pos)
        rng.shuffle(atoms)
        ok = True
        for a in atoms:
            fixed = {s: sig.get(P[pos[a]], s) for s in S}
            for b in st.pts:
                if b in partners[a]: fixed[b] = sig.get(P[pos[a]], P[pos[b]])
            others = [b for b in st.pts if b not in fixed]
            rng.shuffle(others)
            asg = st.extend_greedy(a, fixed, others, rng)
            if asg is None: ok = False; break
            st.add(a, asg)
        if ok:
            assert st.check_all(st.pts)
            return sig, S, P, st, pos, partners
    return None

# ---------------------------------------------------------------- strategies
def comp_value(t, c): return t[c]

def run(K, comps_info, mainorder, nS, m, ntup, reuse, rng, verbose=False):
    """comps_info: list of (component index, strategy name, target at i)"""
    inst = random_config(K, mainorder, nS, m, ntup, reuse, rng)
    if inst is None: return "skip"
    sig, S, P, st, pos, partners = inst
    i = rng.randrange(m) if mainorder is None or rng.random() < 0.5 else m - 1
    # the centre
    w = ('w', 0)
    fixed = {s: sig.get(P[i], s) for s in S}
    others = [x for x in st.pts if x not in fixed]
    asg = st.extend_greedy(w, fixed, others, rng)
    assert asg is not None
    st.add(w, asg)
    twins = twin_types(K)
    counter = [0]
    atoms = list(pos)
    def h(y): return st.get(y, w)
    def legal(y, new):
        assigned = {b: st.get(y, b) for b in S + list(partners[y])}
        assigned[w] = new
        return st.consistent_new(('new',), assigned) if False else _cons(y, assigned)
    def _cons(y, assigned):
        Kc = st.K
        items = list(assigned.items())
        for (b, tb), (c, tc) in itertools.combinations(items, 2):
            if not Kc.tri(Kc.rev(tb), tc, st.get(b, c)): return False
        return True
    def do_move(y, new):
        if not legal(y, new):
            return "illegal move"
        # twin step: a twin type tau0 = t(y, y') with triangle (y, y', w) ok
        old = h(y)
        tau0 = None
        for tau in twins:
            # triangle (y, y', w): t(y,y') = tau, t(y',w) = new, t(y,w) = old
            if K.tri(tau, new, old): tau0 = tau; break
        if tau0 is None: return "no twin step"
        y2 = ('a', 'n%d' % counter[0]); counter[0] += 1
        fixed = {b: st.get(y, b) for b in S + list(partners[y])}
        fixed[w] = new
        fixed[y] = K.rev(tau0)   # t(y', y) = rev(tau0)
        others = [b for b in st.pts if b not in fixed]
        rng.shuffle(others)
        asg = st.extend_greedy(y2, fixed, others, rng)
        if asg is None: return "realisation failed"
        MOVES[0] += 1
        st.add(y2, asg)
        # rename: y2 replaces y
        st.pts.remove(y)
        pos[y2] = pos.pop(y)
        partners[y2] = partners.pop(y)
        for p in partners[y2]:
            partners[p].discard(y); partners[p].add(y2)
        atoms.remove(y); atoms.append(y2)
        return None
    # targets
    def target(y, c, at_i):
        if pos[y] != i:
            return sig.get(P[pos[y]], P[i])[c]
        return at_i(h(y)[c]) if callable(at_i) else at_i
    for (c, strat, at_i) in comps_info:
        res = STRATS[strat](K, c, atoms, pos, partners, h, target, at_i, do_move, i)
        if res: return res
    # final check
    for y in atoms:
        if pos[y] != i and h(y) != sig.get(P[pos[y]], P[i]):
            return "target not reached"
    if not st.check_all(S + atoms + [w]): return "final structure not in the age"
    # merge condition: w has the type of the atoms at position i over S u partners
    for z in atoms:
        if pos[z] == i:
            for b in S + list(partners[z]):
                if st.get(w, b) != st.get(z, b): return "merge condition fails"
    return "ok"

def with_comp(t, c, v):
    t = list(t); t[c] = v; return tuple(t)

# --- unit-step lattice paths (Lemma R / difference lemma)
def enc_order(v): return (0,) if v == 1 else (1,)          # y < w -> 0
def dec_order(e): return 1 if e[0] == 0 else -1
def enc_poset(v): return (-v,)                              # y < w in P -> -1
def dec_poset(e): return -e[0]
def enc_linposet(v):
    l = 0 if v[0] == 1 else 1
    return (l, -v[1])
def dec_linposet(e):
    l, p = e
    return (1 if l == 0 else -1, -p)
def enc_metric(v): return (v,)
def dec_metric(e): return e[0]
ENC = {'order': (enc_order, dec_order), 'poset': (enc_poset, dec_poset),
       'linposet': (enc_linposet, dec_linposet), 'metric': (enc_metric, dec_metric)}

def lattice_path(K, c, atoms, pos, partners, h, target, at_i, do_move, i, kind, mode):
    enc, dec = ENC[kind]
    comp = K.comps[c]
    def valid(e):
        try: v = dec(e)
        except Exception: return False
        return v in comp.types
    def phase(goal_of):
        # move every coordinate toward goal_of(y) by unit steps
        while True:
            cand = []
            for y in list(atoms):
                e = enc(h(y)[c]); g = goal_of(y)
                for k in range(len(e)):
                    if e[k] != g[k]:
                        d = 1 if g[k] > e[k] else -1
                        e2 = list(e); e2[k] += d; e2 = tuple(e2)
                        if valid(e2): cand.append((y, e2))
            if not cand:
                return None
            moved = False
            for y, e2 in cand:
                new = with_comp(h(y), c, dec(e2))
                # legal?
                r = do_move(y, new) if _legal_probe(y, new) else "skip"
                if r is None: moved = True; break
                if r != "skip": return r
            if not moved:
                return "stuck"
    def _legal_probe(y, new):
        return True
    tgt = {}
    for y in atoms: tgt[y] = enc(target(y, c, at_i))
    # the meet or the join of h and t
    mid = {}
    for y in atoms:
        e = enc(h(y)[c]); g = tgt[y]
        mid[y] = tuple(min(a, b) if mode == 'meet' else max(a, b) for a, b in zip(e, g))
    # atoms are renamed during moves: keep goals by position in the list
    ids = {y: y for y in atoms}
    goals1, goals2 = {}, {}
    for y in atoms: goals1[y] = mid[y]; goals2[y] = tgt[y]
    return run_phases(K, c, atoms, pos, partners, h, do_move, enc, dec, valid, [goals1, goals2])

def run_phases(K, c, atoms, pos, partners, h, do_move, enc, dec, valid, goal_list):
    # goals are attached to atoms; when an atom is replaced, the new atom
    # inherits the goals (it is the last element of atoms)
    for goals in goal_list:
        while True:
            moved = False
            stuck_reason = None
            for y in list(atoms):
                e = enc(h(y)[c]); g = goals[y]
                if e == g: continue
                for k in range(len(e)):
                    if e[k] == g[k]: continue
                    d = 1 if g[k] > e[k] else -1
                    e2 = list(e); e2[k] += d; e2 = tuple(e2)
                    if not valid(e2): continue
                    new = with_comp(h(y), c, dec(e2))
                    r = do_move(y, new)
                    if r is None:
                        ynew = atoms[-1]
                        for gl in goal_list:
                            gl[ynew] = gl.pop(y)
                        moved = True; break
                    elif r != "illegal move":
                        return r
                if moved: break
            if not moved:
                if all(enc(h(y)[c]) == goals[y] for y in atoms): break
                return "stuck"
    return None

def strat_lattice(kind, mode):
    def f(K, c, atoms, pos, partners, h, target, at_i, do_move, i):
        enc, dec = ENC[kind]
        comp = K.comps[c]
        def valid(e):
            v = dec(e)
            return v in comp.types
        tgt = {y: enc(target(y, c, at_i)) for y in atoms}
        mid = {}
        for y in atoms:
            e = enc(h(y)[c]); g = tgt[y]
            mid[y] = tuple(min(a, b) if mode == 'meet' else max(a, b) for a, b in zip(e, g))
        return run_phases(K, c, atoms, pos, partners, h, do_move, enc, dec, valid, [mid, tgt])
    return f

def strat_middle(K, c, atoms, pos, partners, h, target, at_i, do_move, i):
    """M_3^c: 3 -> 2, then unpinned 1 -> 2, then the reverse path from t"""
    # compute the path from the target t to the middle c, on paper, then
    # replay it reversed.  Phase A/B from h; then reverse of phase A/B from t.
    def sweep(get, setv, legal_check):
        pass
    # forward: from h
    for frm in (3, 1):
        progress = True
        while progress:
            progress = False
            for y in list(atoms):
                if h(y)[c] == frm:
                    new = with_comp(h(y), c, 2)
                    r = do_move(y, new)
                    if r is None: progress = True; break
                    if r != "illegal move": return r
    # now values are 2 or (pinned) 1.  Reverse path from t: compute on a copy.
    tval = {y: target(y, c, at_i) for y in atoms}
    # simulate the forward procedure on tval to get the order of changes
    cur = dict(tval)
    seq = []
    def legal_abs(y, v, cur):
        # local consistency of value v at y given cur on partners
        comp = K.comps[c]
        for p in partners[y]:
            q = None
        return True
    # in the target, moving 3 -> 2 then 1 -> 2: record and replay reversed
    order = []
    for frm in (3, 1):
        for y in list(atoms):
            if cur[y] == frm:
                order.append((y, frm))
    # replay reversed: set y from 2 back to frm, in reverse order
    for y, frm in reversed(order):
        if h(y)[c] == frm: continue
        new = with_comp(h(y), c, frm)
        r = do_move(y, new)
        if r is not None: return "middle: reverse step: " + r
        ynew = atoms[-1]
        # rename in order list
        order = [(ynew if a == y else a, f) for a, f in order]
    return None

def strat_neutral(K, c, atoms, pos, partners, h, target, at_i, do_move, i):
    """U_4: nu(1)=nu(2)=2, nu(3)=nu(4)=3, e = 2; three phases"""
    nu = {1: 2, 2: 2, 3: 3, 4: 3}
    def phase(goal):
        for y0 in list(atoms):
            pass
    # phase 1
    for idx in range(len(atoms)):
        pass
    def apply(goal_fn):
        todo = list(atoms)
        for y in todo:
            if y not in atoms: continue
            g = goal_fn(y)
            if h(y)[c] == g: continue
            r = do_move(y, with_comp(h(y), c, g))
            if r is not None: return r
        return None
    r = apply(lambda y: nu[h(y)[c]])
    if r: return "phase1: " + r
    r = apply(lambda y: 2 if pos[y] == i else nu[target(y, c, at_i)])
    if r: return "phase2: " + r
    r = apply(lambda y: 2 if pos[y] == i else target(y, c, at_i))
    if r: return "phase3: " + r
    return None

def strat_free(K, c, atoms, pos, partners, h, target, at_i, do_move, i):
    for y in list(atoms):
        if y not in atoms: continue
        g = target(y, c, at_i)
        if h(y)[c] != g:
            r = do_move(y, with_comp(h(y), c, g))
            if r: return "free: " + r
    return None

STRATS = {
    'free': strat_free,
    'order': strat_lattice('order', 'meet'),
    'poset': strat_lattice('poset', 'meet'),
    'linposet': strat_lattice('linposet', 'meet'),
    'metric_join': strat_lattice('metric', 'join'),
    'metric_meet': strat_lattice('metric', 'meet'),
    'middle': strat_middle,
    'neutral': strat_neutral,
}

MOVES = [0]
KEEP = lambda v: v   # target at position i: keep the current value

def main():
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    reps = int(sys.argv[2]) if len(sys.argv) > 2 else 200
    rng = random.Random(seed)
    tests = []
    for delta in (4, 5, 6, 7):
        K = Product([Order(), Metric(delta)])
        tests.append(("U_%d (raise/lower)" % delta, K, [(0, 'order', KEEP), (1, 'metric_join', 2)], 0))
    K = Product([Order(), Metric(4)])
    tests.append(("U_4 (neutral, 3 phases)", K, [(0, 'order', KEEP), (1, 'neutral', 2)], 0))
    K = Product([Order(), Metric(3, perim=7)])
    tests.append(("M_3^c (middle)", K, [(0, 'order', KEEP), (1, 'middle', 1)], 0))
    K = Product([LinPoset()])
    tests.append(("T2", K, [(0, 'linposet', KEEP)], None))
    K = Product([Order(), Order()])
    tests.append(("T1", K, [(0, 'order', KEEP), (1, 'order', KEEP)], 0))
    K = Product([Order(), Poset()])
    tests.append(("T3", K, [(0, 'order', KEEP), (1, 'poset', KEEP)], 0))
    K = Product([LinPoset(), Order()])
    tests.append(("PL", K, [(0, 'linposet', KEEP), (1, 'order', KEEP)], None))
    K = Product([LinPoset(), Graph()])
    tests.append(("PG", K, [(0, 'linposet', KEEP), (1, 'free', KEEP)], None))
    K = Product([LinPoset(), LinPoset()])
    tests.append(("2P", K, [(0, 'linposet', KEEP), (1, 'linposet', KEEP)], None))
    K = Product([Order(), Order(), Order()])
    tests.append(("L3", K, [(0, 'order', KEEP), (1, 'order', KEEP), (2, 'order', KEEP)], 0))
    K = Product([Order(), Graph(), Order()])
    tests.append(("GL", K, [(0, 'order', KEEP), (1, 'free', KEEP), (2, 'order', KEEP)], 0))
    if len(sys.argv) > 3 and sys.argv[3] == 'control':
        tests = []
        for delta in (5, 6):
            K = Product([Order(), Metric(delta)])
            tests.append(("control U_%d with meet first" % delta, K, [(0, 'order', KEEP), (1, 'metric_meet', 2)], 0))
        K = Product([Order(), Metric(3, perim=7)])
        tests.append(("control M_3^c with join first", K, [(0, 'order', KEEP), (1, 'metric_join', 1)], 0))
        tests.append(("control M_3^c with meet first", K, [(0, 'order', KEEP), (1, 'metric_meet', 1)], 0))
    for name, K, info, mo in tests:
        MOVES[0] = 0
        stats = {}
        for r in range(reps):
            nS = rng.randrange(0, 4); m = rng.randrange(2, 5)
            ntup = rng.randrange(2, 7); reuse = rng.choice([0.3, 0.5, 0.7])
            if mo is None:
                # main order = the L of component 0 (linposet): handled by
                # treating positions increasing in component 0's order
                res = run_linmain(K, info, nS, m, ntup, reuse, rng)
            else:
                res = run(K, info, mo, nS, m, ntup, reuse, rng)
            stats[res] = stats.get(res, 0) + 1
        print(name, stats, 'moves', MOVES[0], flush=True)

def run_linmain(K, info, nS, m, ntup, reuse, rng):
    # the main order is the first coordinate of the type of component 0
    class Wrap:
        pass
    return run(KWrap(K), info, 'lin0', nS, m, ntup, reuse, rng)

class KWrap:
    """exposes the order coordinate of component 0 (a LinPoset) as the main
    order for random_sigma"""
    def __init__(self, K):
        self.K = K; self.comps = K.comps; self.types = K.types; self.name = K.name
    def rev(self, t): return self.K.rev(t)
    def tri(self, a, b, c): return self.K.tri(a, b, c)

_orig_random_sigma = random_sigma
def random_sigma(K, mainorder, nS, m, rng):
    if mainorder == 'lin0':
        # build a view in which the main order is t[0][0]
        class View:
            pass
        V = View()
        V.types = K.types; V.rev = K.rev; V.tri = K.tri
        # emulate t[mainorder] by indexing: wrap types
        return _sigma_with_key(K, lambda t: t[0][0], nS, m, rng)
    return _sigma_with_key(K, (lambda t: t[mainorder]) if mainorder is not None else None, nS, m, rng)

def _sigma_with_key(K, key, nS, m, rng):
    for _ in range(1000):
        st = Struct(K)
        S = [('s', k) for k in range(nS)]
        P = [('p', j) for j in range(m)]
        if key is not None:
            seq = S + P
            rng.shuffle(seq)
            ps_sorted = sorted([x for x in seq if x[0] == 'p'], key=lambda x: x[1])
            it = iter(ps_sorted)
            seq = [next(it) if x[0] == 'p' else x for x in seq]
            rank = {x: r for r, x in enumerate(seq)}
        ok = True
        for x in S + P:
            assigned = {}
            for o in st.pts:
                cands = K.types[:]
                if key is not None:
                    want = 1 if rank[x] < rank[o] else -1
                    cands = [t for t in cands if key(t) == want]
                rng.shuffle(cands)
                for t in cands:
                    if all(K.tri(K.rev(t), assigned[b], st.get(o, b)) for b in assigned):
                        assigned[o] = t; break
                else:
                    ok = False; break
            if not ok: break
            st.add(x, assigned)
        if ok: return st, S, P
    raise RuntimeError("no sigma")

if __name__ == "__main__":
    main()

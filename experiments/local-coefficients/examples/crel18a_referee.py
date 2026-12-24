#!/usr/bin/env python3
"""Referee program for proof/18a-crel-main-step.md (used by proof/18a-crel-main-step-check.md).

Written from the statements of 18a, not from the programs of 18a. Python 3, no packages.

  python3 crel18a_referee.py relations 1,2,3     Theorem 6.1, exact, for the groups that contain the stabiliser of a d-set of leaves
  python3 crel18a_referee.py relations 4         the same at d = 4 (about 4 minutes)
  python3 crel18a_referee.py cube SEED N         Lemma 3.4 and Proposition 3.5: all closed D with at most 5 elements, then N random D
  python3 crel18a_referee.py span SEED REPS      Proposition 4.2 for every type of code of level 1 to 4 (REPS = 6: about 10 minutes); balance of the cogs
  python3 crel18a_referee.py example             the worked example and the cherry vector of the check file

Part 1 works with the orbits of G on pairs of d-sets (finite trees whose leaves carry the labels a, b, or both).
Parts 2 and 3 work in a concrete model of the tree T: a leaf is a map from the dyadic rationals to {0,1} that
differs from a fixed map c at finitely many places; two leaves meet at the first place where they differ.
"""
import sys, time, random, itertools
from collections import Counter, defaultdict
from fractions import Fraction as Fr
from functools import lru_cache
sys.setrecursionlimit(10000)

# ====================================================================== Part 1: Theorem 6.1
# pair types: interned trees; leaf = ('L',mask), node = (l,r) ids
tab={}; objs=[]
def intern(o):
    i=tab.get(o)
    if i is None:
        i=len(objs); tab[o]=i; objs.append(o)
    return i
def leaf(m): return intern(('L',m))
def join(x,y):
    if x is None: return y
    if y is None: return x
    return intern((x,y))
def isleaf(i): return objs[i][0]=='L'
@lru_cache(None)
def restrict(i,bit):      # shape of the part with this bit; shape uses mask 1
    if i is None: return None
    o=objs[i]
    if o[0]=='L': return leaf(1) if o[1]&bit else None
    return join(restrict(o[0],bit),restrict(o[1],bit))
@lru_cache(None)
def relabel(i,f):         # f: tuple new mask for masks 0..3
    if i is None: return None
    o=objs[i]
    if o[0]=='L': return leaf(f[o[1]])
    return intern((relabel(o[0],f),relabel(o[1],f)))
def swap(i): return relabel(i,(0,2,1,3))
def splits(i):
    r=[(i,None,0),(None,i,1)]
    o=objs[i]
    if o[0]!='L': r.append((o[0],o[1],2))
    return r
@lru_cache(None)
def merge(A,C):           # all types (a,c), a of shape A, c of shape C
    if A is None and C is None: return frozenset([None])
    if A is None: return frozenset([relabel(C,(0,2,2,3))])
    if C is None: return frozenset([A])
    res=set()
    if isleaf(A) and isleaf(C): res.add(leaf(3))
    for (l1,r1,k1) in splits(A):
        for (l2,r2,k2) in splits(C):
            if k1==k2 and k1<2: continue
            for x in merge(l1,l2):
                for y in merge(r1,r2):
                    res.add(join(x,y))
    return frozenset(res)
@lru_cache(None)
def comp(M,N):            # types (a,c) such that some b has type(a,b)=M, type(b,c)=N
    if restrict(M,2)!=restrict(N,1): return frozenset()
    if M is None: return frozenset([relabel(N,(0,1,2,2)) if N is not None else None]) 
    if N is None: return frozenset([M])
    res=set()
    if isleaf(M) and isleaf(N):
        m,n=objs[M][1],objs[N][1]
        if bool(m&2)==bool(n&1):
            k=(m&1)|(n&2)
            res.add(leaf(k) if k else None)
    for (l1,r1,k1) in splits(M):
        for (l2,r2,k2) in splits(N):
            if k1==k2 and k1<2: continue
            L=comp(l1,l2)
            if not L: continue
            for y in comp(r1,r2):
                for x in L: res.add(join(x,y))
    return frozenset(res)
@lru_cache(None)
def coin(i):              # coinciding points as pairs (path in a, path in c); also has_a, has_c
    o=objs[i]
    if o[0]=='L':
        m=o[1]
        return (frozenset([('','')]) if m==3 else frozenset(), bool(m&1), bool(m&2))
    (p,a1,c1),(q,a2,c2)=coin(o[0]),coin(o[1])
    A=a1 and a2; C=c1 and c2
    s=set()
    for t,ps in (('0',p),('1',q)):
        for (x,y) in ps: s.add(((t+x) if A else x,(t+y) if C else y))
    if A and C: s.add(('',''))
    return (frozenset(s),a1 or a2,c1 or c2)
def eqset(i): return frozenset(x for (x,y) in coin(i)[0] if x==y)
def shapes(n):
    if n==1: return [leaf(1)]
    return [intern((l,r)) for k in range(1,n) for l in shapes(k) for r in shapes(n-k)]
def show(i):
    o=objs[i]
    return 'x' if o[0]=='L' else '('+show(o[0])+show(o[1])+')'
def positions(i,p=''):
    o=objs[i]
    return [p] if o[0]=='L' else [p]+positions(o[0],p+'0')+positions(o[1],p+'1')
def closed(S):
    for x in S:
        for y in S:
            if not x.startswith(y) and not y.startswith(x):
                k=0
                while x[k]==y[k]: k+=1
                if x[:k] not in S: return False
    return True
def run(d,maxt=1e9):
    for A in shapes(d):
        t0=time.time()
        types=merge(A,A); pos=positions(A)
        subs=[frozenset(p for k,p in enumerate(pos) if m>>k&1) for m in range(1<<len(pos))]
        cl=[s for s in subs if closed(s)]
        eq={t:eqset(t) for t in types}
        assert set(eq.values())==set(cl), 'Eq sets'
        bad=0; done=0; stats={}
        for R in types:
            Y=eq[R]
            target={t for t in types if eq[t]>=Y}
            E={R,swap(R)}; fr=list(E); gens=[R,swap(R)]; n=0
            while fr and len(E)<len(target):
                t=fr.pop()
                for g in gens:
                    new=comp(t,g)-E; n+=1
                    E|=new; fr.extend(new)
                    if len(E)>=len(target): break
            assert E<=target,'upper bound'
            if len(E)!=len(target): bad+=1
            done+=1
            if time.time()-t0>maxt: break
        # joins
        rep={}
        for t in types: rep.setdefault(eq[t],[]).append(t)
        jbad=0
        for Y1 in cl:
            for Y2 in cl:
                ok=False
                for a in rep[Y1]:
                    for b in rep[Y2]:
                        if any(eq[t]==Y1&Y2 for t in comp(a,b)): ok=True;break
                    if ok: break
                if not ok: jbad+=1
        print(d,show(A),'types',len(types),'closed subsets',len(cl),'orbitals tested',done,'generated relation is not "same Y":',bad,'joins bad',jbad,'%.1fs'%(time.time()-t0),flush=True)

# ====================================================================== Parts 2 and 3: the concrete model
# ---------- a concrete model of T: leaves are maps Q_dyadic -> {0,1} that differ from c at finitely many places
def c(q):
    n=q.numerator
    if q.denominator==1: return n%2
    return ((n-1)//2)%2
# a leaf is ('L',flips); a node is ('N',height,flips below the height); a smaller height is higher in the tree
def height(y): return None if y[0]=='L' else y[1]
def flips(y): return y[-1]
def val(y,q): return c(q)^(q in flips(y))
def cut(F,q): return frozenset(f for f in F if f<q)
def below(y,z):
    """side of z on which y lies, or None if y is not strictly below z"""
    if z[0]=='L': return None
    q=z[1]
    if y[0]=='N' and y[1]<=q: return None
    return val(y,q) if cut(flips(y),q)==z[2] else None
def meet(y,z):
    """meet of two incomparable elements"""
    q=min(flips(y)^flips(z)); return ('N',q,cut(flips(y),q))
def comparable(y,z): return y==z or below(y,z) is not None or below(z,y) is not None
def is_closed(S):
    return all(comparable(a,b) or meet(a,b) in S for a,b in itertools.combinations(S,2))
def closure(S):
    S=set(S); return frozenset(S|{meet(a,b) for a,b in itertools.combinations(S,2) if not comparable(a,b)})
def rnd(lo,hi,want=None,y=None):
    """random dyadic in (lo,hi); if want is given, the value of y there is want"""
    if lo is None and hi is None: lo,hi=Fr(-4),Fr(4)
    elif lo is None: lo=hi-random.randint(1,3)
    elif hi is None: hi=lo+random.randint(1,3)
    e=1
    while True:
        k=2**e; a=lo*k; b=hi*k
        n=random.randint(a.numerator//a.denominator, b.numerator//b.denominator+1); q=Fr(n,k)
        if lo<q<hi and (want is None or val(y,q)==want): return q
        if random.random()<0.3: e+=1
def setval(F,q,v): return (F-{q}) if c(q)==v else (F|{q})
def noise(lo,hi):
    if random.random()<0.6: return frozenset()
    return frozenset(rnd(lo,hi) for _ in range(random.randint(1,2)))
# abstract sided trees: 'x' leaf; (l,r) node with l,r None or a tree
def realise(t,P,lo,out,path=''):
    if t is None: return
    if t=='x': out[path]=('L',P|noise(lo,None)); return
    q=rnd(lo,None); F=P|frozenset(f for f in noise(lo,q)); z=('N',q,F); out[path]=z
    for s in (0,1): realise(t[s],setval(F,q,s),q,out,path+str(s))
def greatest(S):
    S=list(S); g=S[0]
    for y in S[1:]:
        if below(g,y) is not None: g=y
    assert all(y==g or below(y,g) is not None for y in S); return g
def side(S,z,s): return [y for y in S if below(y,z)==s]
def parent(S,g):
    up=[z for z in S if below(g,z) is not None]
    return None if not up else max(up,key=lambda z:z[1])   # least = greatest height value
def as_tree(S):
    if not S: return None
    g=greatest(S)
    return 'x' if g[0]=='L' else (as_tree(side(S,g,0)),as_tree(side(S,g,1)))
def pos_map(S,path=''):
    if not S: return {}
    g=greatest(S); r={path:g}
    if g[0]=='N':
        for s in (0,1): r.update(pos_map(side(S,g,s),path+str(s)))
    return r
def level(t):
    if t=='x': return 1
    return sum(1 if u is None else level(u) for u in t)
def generators(t,path=''):
    if t is None: return {}
    if t=='x': return {path:'leaf'}
    r={}
    occ=[s for s in (0,1) if t[s] is not None]
    if len(occ)==0: r[path]='empty'
    if len(occ)==1: r[path]='one%d'%occ[0]
    for s in (0,1): r.update(generators(t[s],path+str(s)))
    return r
def copy_branch(B,P,lo,m):
    """copy the closed set B below a new place with prefix P above height lo; fills the dict m"""
    if not B: return
    g=greatest(B)
    if g[0]=='L': m[g]=('L',P|noise(lo,None)); return
    q=rnd(lo,None); F=P|noise(lo,q); m[g]=('N',q,F)
    for s in (0,1): copy_branch(side(B,g,s),setval(F,q,s),q,m)
def node_on_edge(lo,g,s):
    q=rnd(lo,height(g),s,g); return ('N',q,cut(flips(g),q))
def leaf_beside(k,g):
    q=k[1]; return ('L',setval(k[2],q,1-val(g,q))|noise(q,None))
def is_shift(X,gens,pm,sig,sh):
    for p,k in gens.items():
        g=pm[p]; h=sh[p]; a=parent(X,g)
        w=h if g[0]=='N' else (None if comparable(g,h) else meet(g,h))
        if w is None or w[0]!='N' or (g[0]!=h[0]): return False
        if below(g,w)!=sig[p]: return False
        if a is not None and below(w,a) is None: return False
    return True
def cog(X,gens,pm,sh):
    r=defaultdict(int); ps=list(gens)
    for m in range(1<<len(ps)):
        U=[ps[i] for i in range(len(ps)) if m>>i&1]
        S=frozenset((X-{pm[p] for p in U})|{sh[p] for p in U}); r[S]+=(-1)**len(U)
    return {k:v for k,v in r.items() if v}
def closed_subsets(D):
    D=list(D)
    for m in range(1<<len(D)):
        S=frozenset(D[i] for i in range(len(D)) if m>>i&1)
        if is_closed(S): yield S
# ---------- test A: Lemma 3.4 and Proposition 3.5
def test_cube(D,X,sig,mode='ok'):
    """returns the string 'ok' or the name of the first property that fails"""
    D=frozenset(D); t=as_tree(X); gens=generators(t); pm=pos_map(X)
    moves=[]; new={}; copies={}
    for p,k in gens.items():
        g=pm[p]; a=parent(D,g); lo=None if a is None else a[1]; s=sig[p]
        if k=='leaf':
            kk=node_on_edge(lo,g,s); moves.append((p,'m',frozenset([g]))); new[p]=(leaf_beside(kk,g),)
        elif k!='empty':
            h=node_on_edge(lo,g,s); B=side(D,g,1-s); mm={}
            copy_branch(B,setval(h[2],h[1],1-s),h[1],mm)
            moves.append((p,'m',frozenset([g]+B))); new[p]=(h,); copies[p,'m']=mm
        else:
            r=node_on_edge(lo,g,1-s); q=node_on_edge(r[1],g,s)
            if mode=='swap': r=node_on_edge(lo,g,s); q=node_on_edge(r[1],g,1-s); q,r=r,q   # q above r: a wrong order
            Bs,Bo=side(D,g,s),side(D,g,1-s); m1={}; m2={}
            copy_branch(Bs,setval(r[2],r[1],s),r[1],m1); copy_branch(Bo,setval(q[2],q[1],1-s),q[1],m2)
            moves+= [(p,'l',frozenset([g]+Bs)),(p,'r',frozenset([g]+Bo))]
            new[p]=(q,r); copies[p,'l']=m1; copies[p,'r']=m2
    inv={pm[p]:p for p in gens}
    images=[]
    for m in range(1<<len(moves)):
        V={(moves[i][0],moves[i][1]) for i in range(len(moves)) if m>>i&1}
        f={}
        for y in D:
            if y in inv:
                p=inv[y]
                if gens[p]=='empty': f[y]=new[p][1] if (p,'l') in V else new[p][0] if (p,'r') in V else y
                else: f[y]=new[p][0] if (p,'m') in V else y
            else:
                f[y]=y
                for (p,k,mv) in moves:
                    if y in mv and (p,k) in V: f[y]=copies[p,k][y]
        if len(set(f.values()))!=len(D): return 'not injective'
        if not is_closed(frozenset(f.values())): return 'D_V not closed'
        for y in D:
            if y[0]!=f[y][0]: return 'type'
            for z in D:
                if y!=z and below(y,z)!=below(f[y],f[z]): return 'not an isomorphism'
        images.append((f,(-1)**len(V)))
    def P(Y):
        r=defaultdict(int)
        for f,sg in images: r[frozenset(f[y] for y in Y)]+=sg
        return {k:v for k,v in r.items() if v}
    for Y in closed_subsets(D):
        if not X<=Y:
            test_cube.killed+=1
            if P(Y): return 'P(Y) != 0'
    sh={p:new[p][0] for p in gens}
    if not is_shift(X,gens,pm,sig,sh): return 'not a shift'
    if P(X)!=cog(X,gens,pm,sh): return 'P(X) is not the cog'
    return 'ok'
test_cube.killed=0
def sigmas(gens):
    ps=list(gens); opts=[(0,1) if gens[p] in('leaf','empty') else (int(gens[p][3]),) for p in ps]
    for c_ in itertools.product(*opts): yield dict(zip(ps,c_))
def trees(n):
    if n==0: return [None]
    if n==1: return ['x',(None,None)]
    return [(l,r) for k in range(n) for l in trees(k) for r in trees(n-1-k)]
def rtree(n):
    if n<=0: return None
    if n==1: return random.choice(['x',(None,None)])
    k=random.choice([0,n-1,random.randint(0,n-1)]); return (rtree(k),rtree(n-1-k))
def realised(t):
    d={}; realise(t,frozenset(),None,d); S=frozenset(d.values())
    assert as_tree(S)==t and is_closed(S); return S
# ---------- test B: Proposition 4.2 and the balance of the cogs
def kernel(rows,n,p):
    """basis of the kernel of a matrix (list of dict rows) over F_p"""
    piv={}; 
    for r in rows:
        r={k:v%p for k,v in r.items() if v%p}
        while r:
            k=min(r)
            if k in piv:
                f=r[k]
                for a,b in piv[k].items():
                    v=(r.get(a,0)-f*b)%p
                    if v: r[a]=v
                    else: r.pop(a,None)
            else:
                iv=pow(r[k],p-2,p); piv[k]={a:b*iv%p for a,b in r.items()}; break
    free=[j for j in range(n) if j not in piv]; out=[]
    for j in free:
        x={j:1}
        for k in sorted(piv,reverse=True):
            s=sum(b*x.get(a,0) for a,b in piv[k].items() if a!=k)%p
            if s: x[k]=(-s)%p
        out.append(x)
    return out
def copies_in(Y,t):
    size=len(pos_of(t)); return [S for S in map(frozenset,itertools.combinations(Y,size)) if is_closed(S) and as_tree(S)==t]
def pos_of(t,path=''):
    if t is None: return []
    if t=='x': return [path]
    return [path]+pos_of(t[0],path+'0')+pos_of(t[1],path+'1')
def closed_pos(S):
    for x in S:
        for y in S:
            if not x.startswith(y) and not y.startswith(x):
                k=0
                while x[k]==y[k]: k+=1
                if x[:k] not in S: return False
    return True
def common_shifts(Y,cop,gens,sig,canonical=True):
    memo={}; out=[]
    for X in cop:
        pm=pos_map(X); sh={}
        for p,k in gens.items():
            g=pm[p]; a=parent(X,g); lo=None if a is None else a[1]
            if canonical:
                key=(p,a)
                if key not in memo:
                    r=greatest(Y if a is None else side(Y,a,below(g,a)))
                    n=node_on_edge(lo,r,sig[p]); memo[key]=n if k!='leaf' else leaf_beside(n,r)
                sh[p]=memo[key]
            else:
                b=parent(Y,g); n=node_on_edge(None if b is None else b[1],g,sig[p]); sh[p]=n if k!='leaf' else leaf_beside(n,g)
        assert is_shift(X,gens,pm,sig,sh)
        out.append(cog(X,gens,pm,sh))
    return out
def test_span(Y,t,p,canonical=True):
    """all basis vectors u of B(I) supported in Y; returns (dim, number of failures, bad cogs)"""
    cop=copies_in(Y,t); gens=generators(t); rows=defaultdict(dict)
    for i,X in enumerate(cop):
        pm=pos_map(X)
        for q in gens: rows[q,X-{pm[q]}][i]=1
    ker=kernel(list(rows.values()),len(cop),p)
    if not ker: return 0,0,0
    sig=random.choice(list(sigmas(gens))); cg=common_shifts(Y,cop,gens,sig,canonical)
    fail=0; badc=0; ps=pos_of(t)
    for cc in cg:
        for m in range((1<<len(ps))-1):
            Q=[ps[i] for i in range(len(ps)) if m>>i&1]
            if not closed_pos(Q): continue
            s=defaultdict(int)
            for S,v in cc.items():
                pm=pos_map(S); s[tuple(pm[q] for q in Q)]+=v
            if any(s.values()): badc+=1
        if any(as_tree(S)!=t or not is_closed(S) for S in cc): badc+=1
    for u in ker:
        r=defaultdict(int)
        for i,a in u.items():
            for S,v in cg[i].items(): r[S]=(r[S]+a*v)%p
        r={S:v for S,v in r.items() if v}
        if r!={cop[i]:a for i,a in u.items()}: fail+=1
    return len(ker),fail,badc

# ====================================================================== commands
def cmd_cube(seed,N):
    random.seed(seed); t0=time.time(); res=Counter()
    for n in range(1,6):
        for t in trees(n):
            D=realised(t)
            for X in closed_subsets(D):
                if X:
                    for sig in sigmas(generators(as_tree(X))): res[test_cube(D,X,sig)]+=1
    print('all D with |D| <= 5, all X, all sigma:',dict(res),'| sets Y with P(Y) = 0:',test_cube.killed,'| %.0fs'%(time.time()-t0),flush=True)
    t0=time.time(); res=Counter(); test_cube.killed=0; gmax=0; lev=Counter()
    for _ in range(N):
        D=realised(rtree(random.randint(6,9))); X=closure(random.sample(sorted(D,key=str),random.randint(1,4)))
        tt=as_tree(X); g=generators(tt); gmax=max(gmax,len(g)); lev[level(tt)]+=1
        res[test_cube(D,X,random.choice(list(sigmas(g))))]+=1
    print('random D, 6 <= |D| <= 9:',dict(res),'| sets Y:',test_cube.killed,'| max generators',gmax,'| trials by level of X',sorted(lev.items()),'| %.0fs'%(time.time()-t0),flush=True)
    res=Counter()
    for _ in range(400):
        D=realised(rtree(random.randint(4,8))); X=closure(random.sample(sorted(D,key=str),random.randint(1,3)))
        g=generators(as_tree(X))
        for p in [p for p in g if g[p]=='empty'][:1]:
            z=pos_map(X)[p]
            if side(D,z,0) and side(D,z,1): res[test_cube(D,X,random.choice(list(sigmas(g))),'swap')]+=1
    print('control, q_g above r_g, both sides of the first empty node occupied in D:',dict(res))
def grid(t,cap):
    """a closed Y with the terms of one cog of t, and more copies of t"""
    X=realised(t); gens=generators(t); pm=pos_map(X); Y=set(X); cur=[X]
    for p,k in gens.items():
        g=pm[p]; a=parent(X,g); s=random.choice((0,1)) if not k.startswith('one') else int(k[3])
        n=node_on_edge(None if a is None else a[1],g,s); Y.add(n if k!='leaf' else leaf_beside(n,g))
    Y=set(closure(Y)); cap=max(cap,len(Y)+1)
    for _ in range(30):
        S=random.choice(cur); pm=pos_map(S); p=random.choice(list(gens)); g=pm[p]; a=parent(S,g); k=gens[p]
        s=random.choice((0,1)) if not k.startswith('one') else int(k[3])
        n=node_on_edge(None if a is None else a[1],g,s); h=n
        if k=='leaf': h=leaf_beside(n,g)
        elif k=='empty' and random.random()<.5:
            l=leaf_beside(n,g); q=rnd(n[1],None); h=('N',q,cut(flips(l),q))
        Z=closure(Y|{h})
        if len(Z)<=cap: Y=set(Z); cur.append(frozenset((S-{g})|{h}))
    return frozenset(Y)
def cmd_span(seed,reps):
    random.seed(seed)
    for lv in (1,2,3,4):
        ts=[t for n in range(1,2*lv) for t in trees(n) if t is not None and level(t)==lv]
        t0=time.time(); tot=Counter(); zero=0
        for t in ts:
            got=0
            for r in range(reps):
                Y=grid(t,11); p=(2,3,5)[r%3]; dim,fail,badc=test_span(Y,t,p)
                tot['trials']+=1; tot['u tested']+=dim; tot['(4.1) fails']+=fail; tot['bad cogs']+=badc; got+=dim>0
                if dim and r==0:
                    d2,f2,b2=test_span(Y,t,p,canonical=False); tot['control: u tested']+=d2; tot['control: (4.1) fails']+=f2
            zero+=not got
        print('level',lv,'| types of codes',len(ts),'| types without a vector u != 0:',zero,'|',dict(tot),'| %.0fs'%(time.time()-t0),flush=True)
def cmd_example():
    random.seed(0)
    # D = {b,v,m,x,k,w,n,y,z} with tree ((x,((y,z),w)),v); X = {n,m}; both edges of D above n and m are shorter than in X
    D=realised((('x',(('x','x'),'x')),'x')); pm=pos_map(D); X=frozenset([pm['0'],pm['010']])
    gens=generators(as_tree(X)); print('X has the generators',gens,'; |D| =',len(D))
    for sig in sigmas(gens): print('  sigma',sig,test_cube(D,X,sig))
    # the six-cycle: m1,m2,m3,e,f,n1,n2,n3
    E=(None,(None,(((None),((None,None),(None,None))),(None,None)))); Y=realised(E); q=pos_map(Y)
    m3,m2,e,m1,f,n1,n3,n2=[q[s] for s in ('','1','11','110','1101','11010','11011','111')]
    u={frozenset([n1,m1]):1,frozenset([n1,m2]):-1,frozenset([n2,m2]):1,frozenset([n2,m3]):-1,frozenset([n3,m3]):1,frozenset([n3,m1]):-1}
    t=(None,(None,None)); assert all(as_tree(S)==t for S in u); cop=list(u); gens=generators(t)
    for sig in sigmas(gens):
        r=defaultdict(int)
        for S,cg in zip(cop,common_shifts(Y,cop,gens,sig)):
            for Z,v in cg.items(): r[Z]+=u[S]*v
        print('  six-cycle over Z, sigma',sig,'identity (4.1):',{k:v for k,v in r.items() if v}==u)
    # the cherry vector at d = 2
    Y=realised(('x',(('x','x'),'x'))); q=pos_map(Y); x,x1,y,y1=q['0'],q['100'],q['101'],q['11']
    v={closure([x,y]):1,closure([x1,y]):-1,closure([x,y1]):-1,closure([x1,y1]):1}; t=('x','x'); gens=generators(t)
    r=defaultdict(int)
    for S,cg in zip(v,common_shifts(Y,list(v),gens,{'0':0,'1':0})):
        for Z,a in cg.items(): r[Z]+=v[S]*a
    print('  cherry vector, identity (4.1):',{k:a for k,a in r.items() if a}==v,'(it must be False)')
if __name__=='__main__':
    a=sys.argv[1:]
    if a[:1]==['relations']:
        for d in map(int,a[1].split(',')): run(d)
    elif a[:1]==['cube']: cmd_cube(int(a[1]),int(a[2]))
    elif a[:1]==['span']: cmd_span(int(a[1]),int(a[2]))
    elif a[:1]==['example']: cmd_example()
    else: print(__doc__)

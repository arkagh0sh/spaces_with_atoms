"""Independent model code for the referee check of proof/20.  T is realised concretely: leaves are maps Q->Q with finite support."""
from fractions import Fraction as Fr
import random, itertools
INF=Fr(10**9)
def chi(v): return 0 if Fr(v).denominator%2 else 1
def pick(l,r,c,avoid=()):
    """a value in the open interval (l,r) with chi = c, not in avoid"""
    if l is None: l=(r if r is not None else Fr(0))-random.randint(1,3)
    if r is None: r=l+random.randint(1,3)
    l,r=Fr(l),Fr(r); base=3 if c==0 else 2; k=random.randint(0,2) if c==0 else random.randint(1,3)
    while True:
        den=base**k; lo=(l*den).__floor__()+1; hi=(r*den).__ceil__()-1
        L=[a for a in range(lo,min(hi,lo+40)+1) if (c==0 or a%2) and Fr(a,den) not in avoid]
        if L:
            v=Fr(random.choice(L),den)
            if chi(v)==c and l<v<r: return v
        k+=1
# elements: ('L',entries) ; ('N',prefix,q) ; ('B',prefix,q,val).  entries/prefix: sorted tuple of (pos,val), val!=0
def ent(y): return y[1]+(((y[2],y[3]),) if y[0]=='B' and y[3]!=0 else ())
def depth(y): # positions p with p<d, or p<=d
    if y[0]=='L': return (INF,1)
    return (y[2],0 if y[0]=='N' else 1)     # node: <q ; branch: <=q
def val(y,p):
    for a,v in ent(y):
        if a==p: return v
    return Fr(0)
def cut(e,q): return tuple((a,v) for a,v in e if a<q)
def below(y,z):
    """y is a proper subset of z"""
    if y==z or z[0]=='L': return False
    if depth(y)<depth(z): return False
    if cut(ent(y),z[2])!=z[1]: return False
    return z[0]=='N' or val(y,z[2])==z[3]
def comparable(y,z): return y==z or below(y,z) or below(z,y)
def meet(y,z):
    ey,ez=dict(ent(y)),dict(ent(z)); q=min(p for p in set(ey)|set(ez) if ey.get(p,0)!=ez.get(p,0))
    n=('N',cut(ent(y),q),q); return n,('B',n[1],q,val(y,q)),('B',n[1],q,val(z,q))
def node_of(b): return ('N',b[1],b[2])
def branch_towards(n,y): return ('B',n[1],n[2],val(y,n[2]))
def requirements(y,z):
    r=set()
    for u in (y,z):
        if u[0]=='B': r.add(node_of(u))
    if below(y,z) and z[0]=='N': r.add(branch_towards(z,y))
    if below(z,y) and y[0]=='N': r.add(branch_towards(y,z))
    if not comparable(y,z): r|=set(meet(y,z)) if False else {meet(y,z)[0]}
    return r
def closure(S):
    S=set(S)
    while True:
        T=set(S)
        for y in S: T|=requirements(y,y)
        for y,z in itertools.combinations(S,2): T|=requirements(y,z)
        if T==S: return frozenset(S)
        S=T
def is_closed(S): return closure(S)==frozenset(S)
def closed_subsets(D):
    D=sorted(D,key=repr); ix={y:i for i,y in enumerate(D)}; req=[]
    for i,y in enumerate(D):
        for j in range(i+1):
            m=0
            for r in requirements(y,D[j]): m|=1<<ix[r]
            m&=~((1<<i)|(1<<j))
            if m: req.append(((1<<i)|(1<<j),m))
    out=[]
    for s in range(1<<len(D)):
        if all((s&a)!=a or (s&m)==m for a,m in req): out.append(frozenset(D[i] for i in range(len(D)) if s>>i&1))
    return out
def branches(n,X): return sorted((b for b in X if b[0]=='B' and node_of(b)==n),key=lambda b:b[3])
def bare(X): return sorted((n for n in X if n[0]=='N' and not branches(n,X)),key=repr)
def parent(y,X):
    U=[z for z in X if below(y,z)]
    return min(U,key=lambda z:sum(below(w,z) for w in U)) if U else None
def is_iso(f):
    """f: closed set -> T is an isomorphism of trees with classes onto a closed set: all relations are compared directly"""
    D=list(f)
    if len(set(f.values()))!=len(D) or not is_closed(f.values()): return False
    for y in D:
        if f[y][0]!=y[0]: return False
        if y[0]=='B' and f.get(node_of(y))!=node_of(f[y]): return False
    for y,z in itertools.permutations(D,2):
        if below(y,z)!=below(f[y],f[z]): return False
        if y[0]=='B'==z[0] and node_of(y)==node_of(z):
            if (y[3]<z[3])!=(f[y][3]<f[z][3]) or (chi(y[3])==chi(z[3]))!=(chi(f[y][3])==chi(f[z][3])): return False
    return True
class Flip:
    """the automorphism of A_2cl that acts below the node n by an increasing bijection psi of the values with chi(psi(v)) != chi(v)"""
    def __init__(s,n): s.n=n; s.psi={}
    def p(s,v):
        v=Fr(v)
        if v not in s.psi:
            lo=[a for a in s.psi if a<v]; hi=[a for a in s.psi if a>v]
            s.psi[v]=pick(s.psi[max(lo)] if lo else None, s.psi[min(hi)] if hi else None, 1-chi(v))
        return s.psi[v]
    def __call__(s,y):
        if not below(y,s.n): return y
        q=s.n[2]; w=s.p(val(y,q))
        if y[0]=='B' and y[2]==q: return ('B',y[1],q,w)
        e=tuple(sorted([(a,v) for a,v in y[1] if a!=q]+([(q,w)] if w!=0 else [])))
        return (y[0],e)+y[2:]
def rand_closed(size):
    """random finite closed subset of T"""
    P=[Fr(1),Fr(2),Fr(3)]; V=[Fr(-1),Fr(-1,2),Fr(0),Fr(1,2),Fr(1)]
    while True:
        S=[]
        for _ in range(random.randint(1,3)):
            x=tuple((p,v) for p in P for v in [random.choice(V)] if v!=0)
            t=random.random()
            if t<.45: S.append(('L',x))
            else:
                q=random.choice(P+[Fr(3,2),Fr(5,2)]); n=('N',cut(x,q),q); S.append(n)
                for _ in range(random.randint(0,2)): S.append(('B',n[1],q,random.choice(V)))
        D=closure(S)
        if len(D)<=size: return D

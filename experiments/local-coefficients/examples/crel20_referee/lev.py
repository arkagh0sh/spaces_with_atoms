"""Independent test of Theorem 5.4: W spanned by the orbit of one vector g on d-sets of leaves.  Signed closure (Def. 3.1) versus vectors of W found in windows.
lev.py inst            the instances named in the report or left open by crel20_check.py
lev.py rand D P SEED SECS"""
import sys,time
from functools import cmp_to_key,lru_cache
from collections import Counter,defaultdict
from model import *
def delta(x,y):
    a,b=dict(x),dict(y); q=min(p for p in set(a)|set(b) if a.get(p,0)!=b.get(p,0)); return q,a.get(q,Fr(0)),b.get(q,Fr(0))
def leaf_sort(L):
    def c(x,y):
        if x==y: return 0
        _,u,v=delta(x,y); return -1 if u<v else 1
    return sorted(set(L),key=cmp_to_key(c))
def table(L):
    n=len(L); Q=[[None]*n for _ in range(n)]; R=[[0]*n for _ in range(n)]
    for i in range(n):
        for j in range(i+1,n): q,u,v=delta(L[i],L[j]); Q[i][j]=q; R[i][j]=int(chi(u)==chi(v))
    return Q,R
def code(tb,U):
    Q,R=tb; k=len(U); r=[]
    for a in range(k):
        for b in range(a+1,k):
            r.append(R[U[a]][U[b]])
            for c in range(b+1,k): x,y=Q[U[a]][U[b]],Q[U[b]][U[c]]; r.append((x>y)-(x<y))
    return tuple(r)
def dfs(X):
    def c(y,z):
        if y==z: return 0
        if below(y,z): return 1
        if below(z,y): return -1
        _,b,e=meet(y,z); return -1 if b[3]<e[3] else 1
    return sorted(X,key=cmp_to_key(c))
def setcode(X):
    O=dfs(X); ix={y:i for i,y in enumerate(O)}; r=[]
    for y in O:
        p=parent(y,X); f=0
        if y[0]=='B': f=chi(y[3])^chi(branches(node_of(y),X)[0][3])
        r.append((y[0],-1 if p is None else ix[p],f))
    return tuple(r)
CL={}
def symbols(L,tb,T,named=False):
    """T: increasing index tuple. yields (type, element, component, sign)"""
    ty=code(tb,T); D=dfs(closure([('L',L[i]) for i in T]))
    if ty not in CL:
        ix={y:i for i,y in enumerate(D)}; CL[ty]=[]
        for X in closed_subsets(D):
            B=bare(X); O=dfs(X); sc=setcode(X)
            for r in range(len(B)+1):
                for S in itertools.combinations(B,r): CL[ty].append((tuple(ix[y] for y in O),tuple(sorted(ix[y] for y in S)),(sc,tuple(sorted(O.index(y) for y in S)))))
    for XI,SI,tau in CL[ty]:
        sg=1
        for i in SI: sg*=1-2*chi(branches(D[i],D)[0][3])
        yield tau,(frozenset(D[i] for i in XI),frozenset(D[i] for i in SI)),(ty,XI,SI),sg
def red(rows,v,p):
    while v:
        c=min(v)
        if c not in rows: return v
        q=v[c]
        for k,x in rows[c].items():
            y=(v.get(k,0)-q*x)%p
            if y: v[k]=y
            else: v.pop(k,None)
    return v
def add(rows,v,p):
    v=red(rows,{k:x%p for k,x in v.items() if x%p},p)
    if not v: return False
    c=min(v); iv=pow(v[c],-1,p); rows[c]={k:x*iv%p for k,x in v.items()}; return True
def nf(rows,v,p):
    v={k:x%p for k,x in v.items() if x%p}; out={}
    while v:
        c=min(v)
        if c in rows:
            q=v[c]
            for k,x in rows[c].items():
                y=(v.get(k,0)-q*x)%p
                if y: v[k]=y
                else: v.pop(k,None)
        else: out[c]=v.pop(c)
    return out
def signed_closure(L,g,d,p):
    """dimension of W^± on the d-sets of L; W is spanned by the orbit of g, a vector on d-sets (index tuples) of L"""
    tb=table(L); C=defaultdict(Counter)
    for T,x in g.items():
        for tau,s,comp,sg in symbols(L,tb,T): C[tau,s][comp]+=sg*x
    E=defaultdict(dict)
    for (tau,s),c in C.items(): add(E[tau],dict(c),p)
    base=list(itertools.combinations(range(len(L)),d)); M=defaultdict(dict)
    for i,T in enumerate(base):
        for tau,s,comp,sg in symbols(L,tb,T):
            for k,x in nf(E[tau],{comp:sg},p).items(): M[tau,s,k][i]=x
    rows={}
    for v in M.values(): add(rows,v,p)
    # the kernel of the conditions
    piv=sorted(rows); free=[i for i in range(len(base)) if i not in rows]; K=[]
    for f in free:
        u={f:1}
        for c in reversed(piv):
            s=sum(x*u.get(k,0) for k,x in rows[c].items() if k!=c)%p
            if s: u[c]=-s%p
        K.append(u)
    return base,K
def extend(L,n):
    """random window with n leaves that contains L"""
    W=list(L)
    while len(W)<n:
        y=random.choice(W); Q=sorted({delta(a,b)[0] for a,b in itertools.combinations(W,2)})
        dl=[delta(y,z)[0] for z in W if z!=y]
        if random.random()<.65 and dl: q=random.choice(dl)
        else: q=random.choice(Q)+Fr(random.choice([-1,1]),random.choice([2,3,5,7]))
        vs=sorted({dict(z).get(q,Fr(0)) for z in W if cut(z,q)==cut(y,q)}); i=random.randint(0,len(vs))
        v=pick(vs[i-1] if i else None,vs[i] if i<len(vs) else None,random.randrange(2))
        x=cut(y,q)+(((q,v),) if v else ())
        if x not in W: W.append(x)
    return leaf_sort(W)
def found(L,g,d,p,target,secs,N=(12,17)):
    """vectors of W on the d-sets of L, found in random windows"""
    base=list(itertools.combinations(range(len(L)),d)); num={T:i for i,T in enumerate(base)}; known={}; t0=time.time(); tb0=table(L)
    sup=sorted({i for T in g for i in T}); c0=code(tb0,sup); pos={s:i for i,s in enumerate(sup)}; G=[(tuple(pos[i] for i in T),x) for T,x in g.items()]; w=0
    while len(known)<target and time.time()-t0<secs:
        w+=1; W=extend(L,random.randint(*N)); tb=table(W); loc={W.index(x):i for i,x in enumerate(L)}; rows={}
        for U in itertools.combinations(range(len(W)),len(sup)):
            if code(tb,U)!=c0: continue
            v={}
            for T,x in G:
                V=tuple(U[i] for i in T); v[(1,num[tuple(loc[i] for i in V)]) if all(i in loc for i in V) else (0,V)]=x
            add(rows,v,p)
        for c,v in rows.items():
            if c[0]==1: add(known,{k[1]:x for k,x in v.items()},p)
    return len(known),w
def tree_leaves(w):
    """nested list (as in crel20_check.py) -> leaves"""
    out=[]
    def rec(v,e,q):
        if v=='x': out.append(tuple(e)); return
        vals=[]; lo=None
        for c,_ in v: lo=pick(lo,None,c); vals.append(lo)
        for a,(c,x) in zip(vals,v): rec(x,e+([(Fr(q),a)] if a else []),q+1)
    rec(w,[],1); return out
X='x'
INST=[('hand calculation of Section 7',3,2,[(1,[(1,X),(0,X)]),(0,[(1,[(1,X),(0,X)]),(1,X)])],{(1,2):1,(2,3):2,(3,4):2,(1,4):2}),
 ('same, F_5',5,2,[(1,[(1,X),(0,X)]),(0,[(1,[(1,X),(0,X)]),(1,X)])],{(1,2):1,(2,3):4,(3,4):4,(1,4):4}),
 ('second open instance of my rerun, F_3',3,2,[(1,X),(1,X),(1,[(0,[(1,X),(0,X)]),(1,X)])],{(3,4):1,(2,4):2,(2,3):1,(0,4):2}),
 ('Section 2.2, second example, F_2',2,2,[(0,X),(0,[(1,X),(0,X),(1,X)])],{(0,2):1,(2,3):1,(1,2):1}),
 ('Section 2.2, second example, F_3',3,2,[(0,X),(0,[(1,X),(0,X),(1,X)])],{(0,2):1,(2,3):1,(1,2):2})]
if __name__=='__main__':
    if sys.argv[1]=='inst':
        random.seed(7)
        for name,p,d,w,g in INST:
            L=tree_leaves(w); assert leaf_sort(L)==L
            base,K=signed_closure(L,g,d,p); f=found(L,g,d,p,len(K),25,(13,19))
            print(name,': closure',len(K),'of',len(base),'; found in W',f[0],'after',f[1],'windows')
    else:
        d,p,seed,secs=int(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]),float(sys.argv[5]); random.seed(seed); t0=time.time(); st=Counter(); op=[]
        while time.time()-t0<secs:
            L=extend([(),((Fr(1),random.choice([Fr(1),Fr(1,2)])),)],random.randint(d+1,d+3)); sup=sorted(random.sample(range(len(L)),random.randint(d,min(len(L),d+2))))
            T=list(itertools.combinations(sup,d)); g={a:random.randrange(1,p) for a in random.sample(T,random.randint(min(2,len(T)),min(len(T),5)))}
            if random.random()<.7:            # kill the coefficients at the small signed closed sets, so that g is balanced
                tb=table(L); lim=random.randint(0,3); M=defaultdict(dict)
                for i,a in enumerate(T):
                    for tau,s,comp,sg in symbols(L,tb,a):
                        if len(s[0])<=lim: M[tau,s,comp][i]=sg
                rows={}
                for v in M.values(): add(rows,v,p)
                u={i:random.randrange(p) for i in range(len(T)) if i not in rows}
                for c in sorted(rows,reverse=True): u[c]=-sum(x*u.get(k,0) for k,x in rows[c].items() if k!=c)%p
                g={T[i]:x for i,x in u.items() if x%p}
            if not g: continue
            base,K=signed_closure(L,g,d,p); f=found(L,g,d,p,len(K),6,(11,15) if d==2 else (9,12)); st['instances']+=1
            st['closure proper' if 0<len(K)<len(base) else 'closure trivial']+=1; assert f[0]<=len(K)
            if f[0]<len(K): st['not decided']+=1; op.append((L,g,len(K),f[0],len(base)))
        print('d',d,'F_%d'%p,'seed',seed,dict(st))
        for o in op[:4]: print('   open:',o[2:],code(table(o[0]),range(len(o[0]))),o[1])

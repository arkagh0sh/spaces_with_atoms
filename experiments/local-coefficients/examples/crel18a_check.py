# Sanity check for 18a: (1) cube of copies D_V, extraction; (2) spanning identity.
import random, itertools, sys
from collections import defaultdict
L,N='leaf','node'
class Tree:
    def __init__(s): s.par={}; s.side={}; s.kind={}; s.root=None; s.n=0
    def new(s,kind,par=None,side=None):
        i=s.n; s.n+=1; s.kind[i]=kind; s.par[i]=par; s.side[i]=side; return i
    def child(s,p,t):
        for v in s.par:
            if s.par[v]==p and s.side[v]==t: return v
        return None
    def above(s,v,sigma):           # new node on the edge directly above v; v on side sigma
        w=s.new(N,s.par[v],s.side[v]); s.par[v]=w; s.side[v]=sigma
        if s.root==v: s.root=w
        return w
    def rel(s,y,z):                 # side of z on which y lies, if y<z
        c=y
        while s.par[c] is not None:
            if s.par[c]==z: return s.side[c]
            c=s.par[c]
        return None
    def below(s,z,t): return [y for y in s.par if s.rel(y,z)==t]
    def meet(s,a,b):
        if a==b: return a
        A=[a]
        while s.par[A[-1]] is not None: A.append(s.par[A[-1]])
        c=b
        while c not in A: c=s.par[c]
        return c
def rand_tree(m,rng):               # closed finite set with some unary nodes
    T=Tree()
    def build(k,par,side):
        if k==0: return
        if k==1:
            v=T.new(rng.choice([L,N]),par,side); 
            if par is None: T.root=v
            return
        v=T.new(N,par,side)
        if par is None: T.root=v
        a=rng.randint(0,k-1); build(a,v,0); build(k-1-a,v,1)
    build(m,None,None); return T
def closed(T,S):
    S=set(S)
    return all(T.meet(a,b) in S for a in S for b in S)
def closed_subsets(T,E):
    E=list(E)
    for r in range(len(E)+1):
        for c in itertools.combinations(E,r):
            if closed(T,c): yield frozenset(c)
def generators(T,X): return [g for g in X if closed(T,X-{g})]
def canon(T,X):                     # sorted list: canonical enumeration + type
    X=set(X)
    if not X: return (),()
    top=[x for x in X if all(y==x or T.rel(y,x) is not None for y in X)][0]
    out=[];typ=[]
    def rec(x):
        out.append(x); 
        t=[T.kind[x]]
        for s in (0,1):
            B=[y for y in X if T.rel(y,x)==s]
            if B:
                c=[y for y in B if all(z==y or T.rel(z,y) is not None for z in B)][0]
                t.append(rec(c))
            else: t.append(None)
        return tuple(t)
    ty=rec(top); return tuple(out),ty
def test_extract(rng,m):
    T=rand_tree(m,rng); D=frozenset(T.par)
    cs=[X for X in closed_subsets(T,D) if X]
    X=rng.choice(cs); G=generators(T,X)
    occ={g:[s for s in (0,1) if any(T.rel(y,g)==s for y in X)] for g in G}
    hang={}
    for g in G:
        if T.kind[g]==N: 
            for s in (0,1): hang[g,s]=[y for y in D if T.rel(y,g)==s]
    dpar=dict(T.par); dside=dict(T.side)
    def copy_branch(B,g,w,s):       # copy B (side s of g in D) to side s of w
        mp={y:T.new(T.kind[y]) for y in B}
        for y in B:
            if dpar[y]==g: T.par[mp[y]]=w; T.side[mp[y]]=s
            else: T.par[mp[y]]=mp[dpar[y]]; T.side[mp[y]]=dside[y]
        return mp
    moves=[]; img={}; prime={}      # img[y] = (list of moves, function of status -> image)
    for g in G:
        if T.kind[g]==L:
            sg=rng.choice((0,1)); k=T.above(g,sg); p=T.new(L,k,1-sg)
            moves.append((g,)); img[g]=([(g,)],{(0,):g,(1,):p}); prime[g]=p
        elif len(occ[g])==1:
            s=occ[g][0]; w=T.above(g,s); mp=copy_branch(hang[g,1-s],g,w,1-s)
            mu=(g,); moves.append(mu); img[g]=([mu],{(0,):g,(1,):w}); prime[g]=w
            for y in mp: img[y]=([mu],{(0,):y,(1,):mp[y]})
        else:
            sg=rng.choice((0,1)); q=T.above(g,sg); g1=T.above(q,1-sg)
            # lambda moves branch sg to g1, rho moves branch 1-sg to q
            a=copy_branch(hang[g,sg],g,g1,sg); b=copy_branch(hang[g,1-sg],g,q,1-sg)
            la,ro=(g,'l'),(g,'r'); moves+= [la,ro]
            img[g]=([la,ro],{(0,0):g,(1,0):g1,(0,1):q,(1,1):g1}); prime[g]=q
            for y in a: img[y]=([la],{(0,):y,(1,):a[y]})
            for y in b: img[y]=([ro],{(0,):y,(1,):b[y]})
    def im(y,V):
        if y not in img: return y
        ms,f=img[y]; return f[tuple(int(mu in V) for mu in ms)]
    Dl=sorted(D); rel0={(y,z):T.rel(y,z) for y in Dl for z in Dl}
    # D itself unchanged by the insertions
    PV=[frozenset(c) for r in range(len(moves)+1) for c in itertools.combinations(moves,r)]
    for V in PV:
        DV={y:im(y,V) for y in Dl}
        assert len(set(DV.values()))==len(Dl) and closed(T,DV.values())
        for y in Dl:
            assert T.kind[y]==T.kind[DV[y]]
            for z in Dl: assert T.rel(DV[y],DV[z])==rel0[y,z]
    nk=0
    for Y in closed_subsets(T,D):
        P=defaultdict(int)
        for V in PV: P[frozenset(im(y,V) for y in Y)]+=(-1)**len(V)
        P={k:v for k,v in P.items() if v}
        if not X<=Y: assert not P; nk+=1
        if Y==X:
            C=defaultdict(int)
            for r in range(len(G)+1):
                for U in itertools.combinations(G,r):
                    C[(X-set(U))|{prime[g] for g in U}]+=(-1)**r
            assert P==dict(C) and len(C)==2**len(G)
    return nk,len(G),len(moves)
def nullvec(rows,n,p,rng):
    piv={}; 
    for r in rows:
        r=r[:]
        for c in piv:
            if r[c]: f=r[c]; r=[(a-f*b)%p for a,b in zip(r,piv[c])]
        c=next((i for i,a in enumerate(r) if a),None)
        if c is None: continue
        inv=pow(r[c],-1,p); r=[a*inv%p for a in r]
        for d in piv:
            if piv[d][c]: f=piv[d][c]; piv[d]=[(a-f*b)%p for a,b in zip(piv[d],r)]
        piv[c]=r
    free=[i for i in range(n) if i not in piv]
    x=[0]*n
    for i in free: x[i]=rng.randrange(p)
    for c in piv: x[c]=(-sum(piv[c][i]*x[i] for i in free))%p
    return x,len(free)
def test_span(rng,m,p,mx,drop=False):
    T=rand_tree(m,rng); Y=frozenset(T.par)
    by=defaultdict(list)
    for X in closed_subsets(T,Y):
        if X and len(X)<=mx: by[canon(T,X)[1]].append(X)
    ty=rng.choice([t for t in by if len(by[t])>=4] or list(by)); S=by[ty]
    en=[canon(T,X)[0] for X in S]
    X0=S[0]; gp=[i for i,x in enumerate(en[0]) if closed(T,X0-{x})]
    rows=[]
    for i in gp:
        cl=defaultdict(list)
        for k,X in enumerate(S): cl[X-{en[k][i]}].append(k)
        for c in cl.values(): rows.append([int(k in c) for k in range(len(S))])
    u,dim=nullvec(rows,len(S),p,rng)
    if drop: u=[rng.randrange(p) for _ in S]
    # sigma for each generator position
    sig={}
    for i in gp:
        x=en[0][i]; oc=[s for s in (0,1) if any(T.rel(y,x)==s for y in X0)]
        sig[i]=oc[0] if oc else rng.choice((0,1))
    def par(X,x):
        c=T.par[x]; 
        while c is not None and c not in X: c=T.par[c]
        return c
    loc={}
    for k,X in enumerate(S):
        for i in gp:
            a=par(X,en[k][i]); t=None if a is None else T.rel(en[k][i],a)
            loc[k,i]=(a,t)
    tops={}
    for a,t in set(loc.values()):
        tops[a,t]=[y for y in Y if (a is None or T.rel(y,a)==t) and all(z==y or T.rel(z,y) is not None for z in Y if a is None or T.rel(z,a)==t)][0]
    q={}
    for (a,t),r in tops.items():
        for s in (0,1):
            top=r
            while T.par[top] is not None and T.par[top] not in Y: top=T.par[top]
            q[a,t,s,N]=T.above(top,s)
            while T.par[top] is not None and T.par[top] not in Y: top=T.par[top]
            k=T.above(top,s); q[a,t,s,L]=T.new(L,k,1-s)
    res=defaultdict(int)
    for k,X in enumerate(S): res[X]=(res[X]+u[k])%p
    for k,X in enumerate(S):
        if not u[k]: continue
        pr={i:q[loc[k,i][0],loc[k,i][1],sig[i],T.kind[en[k][i]]] for i in gp}
        for r in range(len(gp)+1):
            for U in itertools.combinations(gp,r):
                XU=(X-{en[k][i] for i in U})|{pr[i] for i in U}
                assert canon(T,XU)[1]==ty and closed(T,XU)
                res[XU]=(res[XU]-(-1)**r*u[k])%p
    return all(v==0 for v in res.values()),dim,any(u)
if __name__=='__main__':
    rng=random.Random(int(sys.argv[1])); n=int(sys.argv[2])
    tot=0; hist=defaultdict(int)
    for _ in range(n):
        nk,g,mv=test_extract(rng,rng.randint(1,8)); tot+=nk; hist[g,mv]+=1
    print('extraction ok; trials',n,'killed sets checked',tot); print('by (generators,moves)',dict(sorted(hist.items())))
    ok=0;nz=0;cnt=0;hd=defaultdict(int)
    for _ in range(n):
        p=rng.choice((2,3,5)); r,dim,a=test_span(rng,rng.randint(4,11),p,5); assert r; nz+=a; hd[min(dim,20)]+=1
    print('spanning ok; trials',n,'with u != 0:',nz)
    bad=0
    for _ in range(n):
        r,dim,a=test_span(rng,rng.randint(4,11),3,5,True); bad+=(not r)
    print('control (random u, not balanced): identity fails in',bad,'of',n)

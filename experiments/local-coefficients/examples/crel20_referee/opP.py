"""Proposition 4.3 of proof/20: the operator P = 2^(-|S|) P_1 Q on random configurations.  Usage: opP.py SEED SECONDS MINSIGNED [control]"""
import sys,time
from collections import Counter
from model import *
def gens(X):
    G=[]
    for y in sorted(X,key=repr):
        if y[0]=='L': G.append(('leaf',y,None))
        elif y[0]=='N':
            B=branches(y,X); occ=[b for b in B if any(below(z,b) for z in X)]
            if not B: G.append(('free',y,None))
            elif len(B)==1 and occ: G.append(('bound',y,B[0]))
            for b in B:
                if b not in occ: G.append(('single' if len(B)==1 else 'multi',b,y))
    return G
def copy_to(y,q,d):
    """y lies inside a branch at the position q; its copy inside the branch d"""
    e=ent(d)+tuple((a,v) for a,v in y[1] if a>q); return (y[0],e)+y[2:]
def chain(g,D,k):
    """k new nodes directly above g, the least first"""
    b=parent(g,D); lo=b[2] if b else (g[2] if g[0]=='N' else min([p for p,_ in g[1]]+[Fr(0)]))-5
    hi=g[2] if g[0]=='N' else lo+5
    supp={p for p,_ in g[1]}; Q=set()
    while len(Q)<k:
        p=lo+(hi-lo)*Fr(random.randint(1,199),200)
        if p not in supp or random.random()<.5: Q.add(p)
    return [('N',cut(g[1],p),p) for p in sorted(Q,reverse=True)]
def pattern(w,g,C,s,avoid=()):
    """branches of the new node w with the order and the classes of the list C; the s-th one contains g"""
    v0=val(g,w[2]); vals=[None]*len(C); vals[s]=v0; av=set(avoid)
    rel=lambda l: chi(v0)^chi(C[l][3])^chi(C[s][3])
    for l in range(s+1,len(C)): vals[l]=pick(vals[l-1],None if random.random()<.8 else vals[l-1]+Fr(1,7),rel(l),av)
    for l in range(s-1,-1,-1): vals[l]=pick(None,vals[l+1],rel(l),av)
    return [('B',w[1],w[2],v) for v in vals]
def family(D,X,S,G,control=False):
    """the list of (sign, map) for the generator G, as in Section 4.2.  The index 1 of the list is the index 1 of the report"""
    sort,g,extra=G; n=extra if sort in('single','multi') else g
    if sort=='leaf':
        w,=chain(g,D,1); v0=val(g,w[2]); d=('B',w[1],w[2],pick(v0,None,chi(v0)))
        x=('L',tuple(sorted(ent(d)+((w[2]+random.randint(1,3),Fr(1)),))))
        return [(1,{g:g}),(-1,{g:x})]
    C=branches(n,D); m=len(C); E=[[y for y in D if below(y,c)] for c in C]; q=n[2]
    def base_map(target,br): return {n:target,**{c:b for c,b in zip(C,br)}}
    def cp(i,d): return {y:copy_to(y,q,d) for y in E[i]}
    ident=lambda i:{y:y for y in E[i]}
    if sort in('single','multi'):
        s=C.index(g); left=C[s-1][3] if s else None; b1=('B',n[1],q,pick(left,g[3],chi(g[3])))
        if sort=='multi': return [(1,{g:g,**ident(s)}),(-1,{g:b1,**cp(s,b1)})]
        w,=chain(n,D,1); br=pattern(w,n,C,s); I={n:n,**{c:c for c in C}}
        for i in range(m): I.update(ident(i))
        one={**I,g:b1,**cp(s,b1)}; two=base_map(w,br)
        for i in range(m):
            if i!=s: two.update(cp(i,br[i]))
        return [(1,I),(-1,one),(-1,{**two,**ident(s)}),(1,{**two,**cp(s,b1)})]
    if sort=='bound':
        s=C.index(extra); w,=chain(n,D,1); br=pattern(w,n,C,s); a=base_map(n,C); b=base_map(w,br)
        for i in range(m):
            if i!=s: a.update(ident(i)); b.update(cp(i,br[i]))
        return [(1,a),(-1,b)]
    def f3(j,qn,ws,avoid):
        d=pattern(qn,n,C,j,avoid); L=[]
        a=base_map(n,C); b=base_map(qn,d)
        for i in range(m): a.update(ident(i)); b.update(ident(i) if i==j else cp(i,d[i]))
        L=[(1,a),(-1,b)]
        for i in range(m):
            if i==j: continue
            w=ws.pop(); br=pattern(w,n,C,i); z=base_map(w,br)
            for l in range(m):
                if l!=i: z.update(cp(l,br[l]))
            L+=[(-1,{**z,**ident(i)}),(1,{**z,**cp(i,d[i])})]
        return L,[x[3] for x in d]
    if n not in S:
        j=0; c=chain(n,D,m); rest=c[1:]; random.shuffle(rest); return f3(j,c[0],rest,())[0]
    i0=random.choice([i for i in range(m) if chi(C[i][3])==0]); i1=random.choice([i for i in range(m) if chi(C[i][3])==1])
    c=chain(n,D,1+2*(m-1)); rest=c[1:]; random.shuffle(rest); L,av=f3(i0,c[0],rest,())
    if not control: L+=f3(i1,c[0],rest,[v for v in av if v!=val(n,c[0][2])])[0]
    return L
def sym(f,Y,T,D):
    """image of [Y,T] with the orientation 'class with chi=0' under the map f; f is defined on D and D has a branch of every node of T"""
    sg=1
    for t in T:
        r={chi(c[3])^chi(f(c)[3]) for c in branches(t,D)}; assert len(r)==1; sg*=1-2*r.pop()
    return (frozenset(map(f,Y)),frozenset(map(f,T))),sg
def is_shift(X,S,G,rep):
    for (sort,g,extra),r in zip(G,rep):
        if sort in('leaf','bound','free'):
            a=parent(g,X); h=r[g]
            if sort=='leaf':
                k,b,c=meet(g,h); ok=h[0]=='L' and b[3]<c[3] and chi(b[3])==chi(c[3]) and (a is None or below(k,a))
            else: ok=h[0]=='N' and below(g,h) and (a is None or below(h,a)) and (sort=='free' or r[extra]==branch_towards(h,g))
        else:
            h=r[g]; ok=h[0]=='B' and node_of(h)==extra and h[3]<g[3] and chi(h[3])==chi(g[3]) and not any(h[3]<=b[3]<g[3] for b in branches(extra,X))
        if not ok: return False
    return True
def trial(minsigned,cap,control):
    D0=rand_closed(11); subs=closed_subsets(D0); cand=[X for X in subs if len(bare(X))>=minsigned and X]
    if not cand: return None
    X=random.choice(cand); BX=bare(X); S=frozenset(BX if random.random()<.5 else random.sample(BX,random.randint(minsigned,len(BX))))
    fl=[(Flip(n),-1 if n in S else 1) for n in BX]
    # Q' = product of (1 + s_n sigma_n): list of (sign, word)
    words=[(1,())]
    for h,s in fl: words=words+[(c*s,w+(h,)) for c,w in words]
    def act(w):
        def f(y):
            for h in w: y=h(y)
            return y
        return f
    for _,w in words: assert is_iso({y:act(w)(y) for y in D0}) and all(act(w)(x)==x for x in X)
    ext=set(D0)
    for n in [y for y in D0 if y[0]=='N']:
        if not branches(n,ext): ext.add(('B',n[1],n[2],random.choice([Fr(0),Fr(1,2)])))
    D=set()
    for _,w in words: D|={act(w)(y) for y in ext}
    D=set(closure(D))
    for n in S:
        for c in (0,1):
            if not any(chi(b[3])==c for b in branches(n,D)): D.add(('B',n[1],n[2],pick(None,None,c)))
    D=frozenset(D); assert is_closed(D) and all(branches(n,D) for n in D if n[0]=='N')
    G=gens(X); 
    size=1
    for g in G: m=len(branches(g[1] if g[0] not in('single','multi') else g[2],D)) if g[0]!='leaf' else 1; size*={'leaf':2,'multi':2,'bound':2,'single':4,'free':2*m*(2 if g[1] in S else 1)}[g[0]]
    if size>cap or len(D)>40: return None
    F=[family(D,X,S,g,control) for g in G]
    mv=[set(f[0][1]) for f in F]; assert all(set(z)==a for f,a in zip(F,mv) for _,z in f) and all(not a&b for a,b in itertools.combinations(mv,2))
    maps=[]
    for lam in itertools.product(*F):
        f={y:y for y in D}; s=1
        for e,z in lam: f.update(z); s*=e
        if size<200 or random.random()<200/size: assert is_iso(f),'g_lambda is not an isomorphism'
        maps.append((s,f))
    def P(Y,T):
        R=Counter()
        for c,w in words:
            (Y1,T1),s1=sym(act(w),Y,T,ext)
            for s,f in maps: k,s2=sym(f.__getitem__,Y1,T1,D); R[k]+=c*s*s1*s2
        return {k:x for k,x in R.items() if x}
    todo=[(Y,T) for Y in subs for r in range(len(bare(Y))+1) for T in map(frozenset,itertools.combinations(bare(Y),r)) if (Y==X and T!=S) or not X<=Y]
    same=[t for t in todo if t[0]==X]; other=[t for t in todo if t[0]!=X]; random.shuffle(other)
    lim=max(3,int(60000/size/len(words))); other=sorted(other[:3*lim],key=lambda t:-len(t[1]))[:lim]
    bad=sum(bool(P(*t)) for t in same+other)
    G1=[(g,f) for g,f in zip(G,F) if not(g[0]=='free' and g[1] in S)]; rep=[f[1][1] for _,f in G1]; assert is_shift(X,S,[g for g,_ in G1],rep),'shift'
    cog=Counter()
    for U in itertools.product((0,1),repeat=len(G1)):
        f={y:y for y in X}
        for u,((sort,g,extra),_),r in zip(U,G1,rep):
            if u: f.update({y:r[y] for y in ([g] if sort!='bound' else [g,extra])})
        assert is_iso(f); cog[frozenset(f.values()),S]+=(-1)**sum(U)
    fac=2**(len(BX)+len(S)); okcog=P(X,S)=={k:fac*x for k,x in cog.items() if x}
    return len(S),len(BX),len(X),len(same),len(other),sum(len(t[1])>0 for t in other),bad,okcog,tuple(sorted(g[0] for g in G)),size
if __name__=='__main__':
    seed,secs,ms=int(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3]); control=len(sys.argv)>4; random.seed(seed); t0=time.time(); st=Counter(); srt=Counter()
    while time.time()-t0<secs:
        r=trial(ms,1500,control)
        if r is None: continue
        s,b,x,same,oth,sg,bad,ok,G,size=r
        st['trials']+=1; st['signed nodes = %d'%s]+=1; st['bare nodes = %d'%b]+=1; st['symbols (X,T), T != S']+=same; st['symbols (Y,T), X not in Y']+=oth; st['of these with T not empty']+=sg
        st['symbols not killed']+=bad; st['P[X,S] is not the cog']+=not ok
        for g in G: srt[g]+=1
    print('seed',seed,'control' if control else '',dict(st)); print('   generators',dict(srt))

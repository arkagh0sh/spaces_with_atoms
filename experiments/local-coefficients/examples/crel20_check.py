#!/usr/bin/env python3
"""Finite tests for proof/20-two-classes.md.  Python 3, no packages.  It imports crel19a_check.py.

  python3 crel20_check.py extract SEED N        Section 4: the signed families with classes, for random D, X and S
  python3 crel20_check.py level D P SEED SECS   W = W^eq at level D over F_P on random instances, for SECS seconds
  python3 crel20_check.py example               the counterexample of Section 2 at d = 2 over F_2, and the same vector over F_3
  python3 crel20_check.py dim1 SEED N           Section 6: blocks with c cyclically permuted classes at d = 1, over F_2 and F_3

The structure: the generic convexly ordered C-relation, and at every node an equivalence relation on the branches with two
dense classes that have no names.  A tree carries a colour 0 or 1 for each branch.  Only "same colour at the same node" is
a relation of the structure.
"""
import sys, random, itertools, time
from collections import Counter, defaultdict
from math import comb
from crel19a_check import Tree, generators, is_shift, closed_subsets, canon_list

class ETree(Tree):
    """a tree of case (infinity) with a colour for each branch"""
    def __init__(s): super().__init__(0); s.col={}
    def copy(s):
        t=ETree(); t.kind=s.kind[:]; t.par=s.par[:]; t.ch=[c[:] for c in s.ch]; t.root=s.root; t.col=dict(s.col); return t
    def branch(s,n,colour,pos=None): b=s.new('B',n,pos); s.col[b]=colour; return b
    def node_above(s,g,num,cols):
        w,br=s.insert_node_above(g,num,len(cols)); s.col.update(zip(br,cols)); return w,br
    def content(s,b,target,src):
        f=s.copy_content(b,target,src); s.col.update({f[y]:s.col[y] for y in f if s.kind[y]=='B'}); return f

def ecode(t,S):
    """canonical form of the closed set S with the relation "same class" at every node"""
    S=set(S)
    if not S: return None
    def rec(y):
        kids=[]
        def coll(z):
            for c in t.ch[z]:
                if c in S: kids.append(c)
                else: coll(c)
        coll(y)
        rel=tuple(t.col[c]^t.col[kids[0]] for c in kids) if t.kind[y]=='N' else ()
        return (t.kind[y],rel)+tuple(rec(c) for c in kids)
    top=[y for y in S if not any(z in S for z in t.up(y))]
    assert len(top)==1
    return rec(top[0])

def bare(t,X): return [n for n in X if t.kind[n]=='N' and not any(b in X for b in t.ch[n])]

# ---------------------------------------------------------------- Section 4: extraction

def rand_etree(size):
    t=ETree(); r=t.new(random.choice('LNNN'))
    def addbr(n):
        for _ in range(random.choice([1,2,2,3])): t.branch(n,random.randrange(2))
    if t.kind[r]=='N': addbr(r)
    for _ in range(50):
        if len(t.kind)>=size: break
        e=[b for b in range(len(t.kind)) if t.kind[b]=='B' and not t.ch[b]]
        if not e: break
        y=t.new(random.choice('LLN'),random.choice(e))
        if t.kind[y]=='N': addbr(y)
    return t

def free_family(t,n,C,E,src,i0,q=None):
    """(F3) with the base branch C[i0].  Returns the terms.  If q is given, it is (node, branch that contains n)."""
    m=len(C); idm={y:y for y in [n]+[z for c,e in zip(C,E) for z in [c]+e]}; c0=[t.col[c] for c in C]
    if q is None:
        fl=random.randrange(2); qn,br=t.node_above(n,i0,[x^fl for x in c0])
    else:
        qn,star=q; k=t.col[star]; br=[None]*m; br[i0]=star
        for l in range(m):
            if l!=i0:
                L=t.ch[qn]; pos=L.index(star) if l<i0 else len(L)
                br[l]=t.branch(qn,k^c0[l]^c0[i0],pos)
    mq={n:qn}; cp=[{y:y for y in e} for e in E]
    for l in range(m):
        mq[C[l]]=br[l]
        if l!=i0: cp[l]=t.content(C[l],br[l],src)
        mq.update(cp[l])
    L=[(1,idm),(-1,mq)]
    for i in range(m):
        if i==i0: continue
        g=n                                   # the greatest new node on the edge above n
        while t.par[g] is not None and t.par[t.par[g]] is not None and t.par[t.par[g]]>=len(src): g=t.par[t.par[g]]
        fl=random.randrange(2); w,bw=t.node_above(g,i,[x^fl for x in c0]); base={n:w}
        for l in range(m):
            base[C[l]]=bw[l]
            if l!=i: base.update(t.content(C[l],bw[l],src))
        x=dict(base); x.update({y:y for y in E[i]}); z=dict(base); z.update(cp[i])
        L+=[(-1,x),(1,z)]
    return L

def families(t0,X,S,double=True):
    """the families for all generators.  Returns D^ and the lists of (sign, partial map)."""
    t=t0.copy(); src=[c[:] for c in t0.ch]; fam=[]
    for (sort,g,oc,gam) in generators(t0,X):
        if sort=='leaf':
            c=random.randrange(2); w,br=t.node_above(g,0,[c,c]); x=t.new('L',br[1]); fam.append([(1,{g:g}),(-1,{g:x})]); continue
        n=t0.par[g] if sort in('single','multi') else g
        C=t0.ch[n]; m=len(C); E=[t0.below(c) for c in C]; idm={y:y for y in [n]+t0.below(n)}; cols=[t0.col[c] for c in C]
        if sort=='multi':
            b1=t.branch(n,t0.col[g],t.ch[n].index(g)); f=t.content(g,b1,src)
            m1={g:b1}; m1.update(f); fam.append([(1,{y:y for y in [g]+t0.below(g)}),(-1,m1)])
        elif sort=='bound':
            s=C.index(oc); fl=random.randrange(2); w,br=t.node_above(n,s,[x^fl for x in cols]); m1={n:w}; idb={n:n}
            for i in range(m):
                m1[C[i]]=br[i]; idb[C[i]]=C[i]
                if i!=s: m1.update(t.content(C[i],br[i],src)); idb.update({y:y for y in E[i]})
            fam.append([(1,idb),(-1,m1)])
        elif sort=='single':
            s=C.index(g); fl=random.randrange(2); w,br=t.node_above(n,s,[x^fl for x in cols])
            b1=t.branch(n,t0.col[g],t.ch[n].index(g)); f=t.content(g,b1,src)
            m1=dict(idm); m1[g]=b1; m1.update(f); base={n:w}
            for l in range(m):
                base[C[l]]=br[l]
                if l!=s: base.update(t.content(C[l],br[l],src))
            a=dict(base); a.update({y:y for y in E[s]}); b=dict(base); b.update(f)
            fam.append([(1,idm),(-1,m1),(-1,a),(1,b)])
        elif n not in S:
            if m==0: w,br=t.node_above(n,0,[0]); fam.append([(1,{n:n}),(-1,{n:w})])
            else: fam.append(free_family(t,n,C,E,src,random.randrange(m)))
        else:
            i0=random.choice([i for i in range(m) if cols[i]==0]); i1=random.choice([i for i in range(m) if cols[i]==1])
            w,br=t.node_above(n,0,[random.randrange(2)]); L=free_family(t,n,C,E,src,i0,(w,br[0]))
            if double: L+=free_family(t,n,C,E,src,i1,(w,br[0]))
            fam.append(L)
    return t,fam

def extract(seed,N,double=True):
    random.seed(seed); trials=0; killed=0; sorts=Counter(); signed=Counter(); bad=0
    while trials<N:
        t0=rand_etree(random.randint(1,8)); X=random.choice(closed_subsets(t0))
        if not X: continue
        B=bare(t0,X); S=frozenset(n for n in B if random.random()<.6)
        if not double and not S: continue
        for n in S:                                # D contains branches of n in both classes
            for c in (0,1):
                if not any(t0.col[b]==c for b in t0.ch[n]): t0.branch(n,c,random.randint(0,len(t0.ch[n])))
        if len(t0.kind)>11: continue
        subs=closed_subsets(t0); gens=generators(t0,X); t,fam=families(t0,X,S,double); D=list(range(len(t0.kind)))
        size=1
        for f in fam: size*=len(f)
        if size>400: continue
        trials+=1; signed[len(S)]+=1
        for g in gens: sorts['signed' if g[1] in S else g[0]]+=1
        movs=[set(f[0][1]) for f in fam]
        assert all(set(m)==mv for f,mv in zip(fam,movs) for s,m in f)
        assert all(not(a&b) for a,b in itertools.combinations(movs,2)) and t.closed(D)
        order0=canon_list(t0,D); cD=ecode(t0,D); maps=[]
        assert ecode(t,D)==cD
        for lam in itertools.product(*fam):
            f={y:y for y in D}; s=1
            for sg,m in lam: f.update(m); s*=sg
            im=[f[y] for y in order0]
            assert len(set(im))==len(D) and t.closed(im) and ecode(t,im)==cD and canon_list(t,im)==im,'copy'
            maps.append((s,f))
        def image(f,Y,T):
            """f([Y;T]) as (set, set, sign); the orientation of T is the class with colour 0"""
            sg=1
            for n in T:
                ds={t0.col[b]^t.col[f[b]] for b in t0.ch[n]}; assert len(ds)==1; sg*=-1 if ds=={1} else 1
            return frozenset(f[y] for y in Y),frozenset(f[n] for n in T),sg
        for Y in subs:
            if X<=Y: continue
            BY=[n for n in bare(t0,Y) if t0.ch[n]]
            for r in range(len(BY)+1):
                for T in itertools.combinations(BY,r):
                    P=Counter()
                    for s,f in maps: a,b,sg=image(f,Y,T); P[a,b]+=s*sg
                    assert not any(P.values()),'kill'; killed+=1
        P=Counter()
        for s,f in maps: a,b,sg=image(f,X,S); P[a,b]+=s*sg
        free=[(g,f) for g,f in zip(gens,fam) if g[1] not in S]; Q=Counter()
        repl=[f[1][1] for g,f in free]
        assert is_shift(t,X,[g for g,f in free],repl),'shift'
        for (sort,g,oc,gam),r in zip([g for g,f in free],repl):
            if sort in('single','multi'): assert t.col[r[g]]==t.col[g]
        for U in itertools.product([0,1],repeat=len(free)):
            f={y:y for y in X}
            for u,(g,_),r in zip(U,free,repl):
                if u: f.update({y:r[y] for y in g[3]})
            XU=frozenset(f.values()); assert t.closed(XU) and ecode(t,XU)==ecode(t0,X)
            Q[XU,S]+=(-1)**sum(U)*2**len(S)
        ok={a:b for a,b in P.items() if b}=={a:b for a,b in Q.items() if b}
        if double: assert ok,'cog'
        else: bad+=not ok
    if double: print('extract: trials',trials,'; signed nodes',dict(signed),'; killed symbols',killed,'; generators',dict(sorts),'; no failure')
    else: print('control (one family at a signed node): P does not fix the symbol in',bad,'of',trials,'trials with a signed node')

# ---------------------------------------------------------------- linear algebra over F_p

class Space:
    def __init__(s,p): s.p=p; s.rows={}
    def reduce(s,v):
        v=dict(v)
        while v:
            c=min(v)
            if c not in s.rows: return v
            q=v[c]
            for k,x in s.rows[c].items():
                y=(v.get(k,0)-q*x)%s.p
                if y: v[k]=y
                else: v.pop(k,None)
        return v
    def add(s,v):
        v={k:x%s.p for k,x in v.items() if x%s.p}
        # full reduction is not necessary: the pivot is the least key
        v=s.reduce(v)
        if not v: return False
        c=min(v); iv=pow(v[c],-1,s.p); s.rows[c]={k:x*iv%s.p for k,x in v.items()}; return True
    def has(s,v): return not s.reduce({k:x%s.p for k,x in v.items() if x%s.p})
    def dim(s): return len(s.rows)

def kernel(cols,p):
    """all relations between the vectors cols[0], cols[1], ... (dicts): a basis of {x : sum x_i cols[i] = 0}"""
    S=Space(p); out=[]
    for i,v in enumerate(cols):
        w={(0,k):x%p for k,x in v.items() if x%p}; w[1,i]=1; w=S.reduce(w)
        if min(w)[0]==1: out.append({k[1]:x for k,x in w.items()})
        else: S.add(w)
    return out

# ---------------------------------------------------------------- windows: full trees with coloured branches

def new_window(n):
    """random full tree with n leaves as a nested list: a leaf is a number, a node is a list of (colour, content)"""
    def rec(k):
        if k==1: return 'x'
        parts=random.choice([2,2,2,3]) if k>2 else 2
        cut=sorted(random.sample(range(1,k),parts-1)); s=[b-a for a,b in zip([0]+cut,cut+[k])]
        return [(random.randrange(2),rec(j)) for j in s]
    return rec(n)

def grow(w):
    """add one leaf at a random place; the old leaves are marked by their numbers"""
    places=[]
    def rec(v):
        places.append(v)
        if isinstance(v,list):
            for c,x in v: rec(x)
    rec(w); pick=random.randrange(len(places)); cnt=[-1]
    def build(v):
        cnt[0]+=1; me=cnt[0]
        r=[(c,build(x)) for c,x in v] if isinstance(v,list) else v
        if me!=pick: return r
        if isinstance(r,list) and random.random()<.6: r.insert(random.randint(0,len(r)),(random.randrange(2),'x')); return r
        c=random.randrange(2),random.randrange(2)
        return [(c[0],r),(c[1],'x')] if random.random()<.5 else [(c[0],'x'),(c[1],r)]
    return build(w)

def fan(w):
    """at a random place: a new node with several new leaves on one side, or several new branches of an old node"""
    places=[]
    def rec(v):
        places.append(v)
        if isinstance(v,list):
            for c,x in v: rec(x)
    rec(w); pick=random.randrange(len(places)); cnt=[-1]; c=random.randrange(2); q=random.choice([0,0,1])
    new=[(c^(random.randrange(2)&q),'x') for _ in range(random.randint(2,4))]
    def build(v):
        cnt[0]+=1; me=cnt[0]
        r=[(a,build(x)) for a,x in v] if isinstance(v,list) else v
        if me!=pick: return r
        if isinstance(r,list) and random.random()<.5: i=random.randint(0,len(r)); return r[:i]+new+r[i:]
        old=[(random.choice([c,c,1-c]),r)]; i=random.choice([0,len(new),random.randint(0,len(new))])
        return new[:i]+old+new[i:]
    return build(w)

def number(w):
    """for each leaf its mark and its path from the root: a list of (node, index of the branch, colour)"""
    out=[]; cnt=[0]
    def rec(v,path):
        if isinstance(v,list):
            me=cnt[0]; cnt[0]+=1
            for i,(c,x) in enumerate(v): rec(x,path+[(me,i,c)])
        else: out.append((v,path))
    rec(w,[]); return out

def meet_data(paths):
    """for i < j: (depth of the meet, the meet, the branch of i, the branch of j); a branch is (index, colour)"""
    M={}
    for i,j in itertools.combinations(range(len(paths)),2):
        a,b=paths[i][1],paths[j][1]; q=0
        while a[q][0]==b[q][0] and a[q][1]==b[q][1]: q+=1
        M[i,j]=(q,a[q][0],a[q][1:],b[q][1:])
    return M

def leaf_code(M,T):
    """isomorphism type of the leaf structure on the increasing tuple T: the order of the meets, and "same class" """
    r=[]
    for (x,y,z) in itertools.combinations(T,3): a,b=M[x,y][0],M[y,z][0]; r.append((a>b)-(a<b))
    return tuple(r),tuple(M[x,y][2][1]==M[x,y][3][1] for x,y in itertools.combinations(T,2))

def thick(w,q):
    """on every edge, with probability q, a new node with 1 to 4 new leaves around the old element; new branches at the old nodes"""
    def leaves(lo,hi): return [(random.randrange(2),'x') for _ in range(random.randint(lo,hi))]
    def rec(v):
        if isinstance(v,list):
            r=[]
            for c,x in v: r+=(leaves(1,2) if random.random()<q else [])+[(c,rec(x))]
            v=r+(leaves(1,2) if random.random()<q else [])
        for _ in range(2):
            if random.random()<q:
                a,b=leaves(0,2),leaves(0,2)
                if a or b: v=a+[(random.randrange(2),v)]+b
        return v
    return rec(w)

def short(M,v):
    """the vector v on a window, as a leaf structure and a vector on it"""
    sup=sorted({x for T in v for x in T}); pos={x:i for i,x in enumerate(sup)}
    return leaf_code(M,sup),len(sup),tuple(sorted((tuple(pos[x] for x in T),c) for T,c in v.items()))

def search(tw,M,g,sig,base,d,p,steps,more=0,until=None):
    """W is spanned by the translates of g.  The function collects vectors of W on the d-sets base.  In each step it takes a random
    window that contains the first one, and the span of translates of vectors that are known to be in W: g, and short vectors that
    earlier steps found.  So every vector that it finds is in W.  It stops when the vectors of sig are in the span."""
    known=Space(p); pool=[short(M,g)]; n=len(number(tw)); lim=(13 if d==2 else 11)+more
    for step in range(steps):
        if all(known.has(b) for b in sig) or until and time.time()>until: return known,step
        z=random.random(); cur=tw; size=n+random.randint(1,max(2,lim-n))
        if z<.4:
            q=.5; cur=thick(tw,q)
            while len(number(cur))>max(lim,n+3): q*=.9; cur=thick(tw,q)
        while len(number(cur))<size: cur=fan(cur) if random.random()<.4 else grow(cur)
        PP,MM=window(cur); N=len(PP); loc={m:i for i,(m,_) in enumerate(PP) if m!='x'}
        key={tuple(loc[x] for x in T):i for i,T in enumerate(base)}; Sp=Space(p)
        use=pool[:1]+random.sample(pool[1:],min(len(pool)-1,9)); byk=defaultdict(list)
        for c,k,v in use: byk[k].append((c,v))
        for k in sorted(byk):
            for U in itertools.combinations(range(N),k):
                cu=leaf_code(MM,U)
                for c,v in byk[k]:
                    if c==cu:
                        h={}
                        for T,x in v: V=tuple(U[i] for i in T); h[(1,key[V]) if V in key else (0,V)]=x
                        Sp.add(h)
        inv={i:T for T,i in key.items()}
        for c,v in Sp.rows.items():
            if c[0]==1: known.add({k[1]:x for k,x in v.items()})
            if len(v)<=3:
                w=short(MM,{(k[1] if k[0]==0 else inv[k[1]]):x for k,x in v.items()})
                if w[1]<=d+2 and w not in pool: pool.append(w)
        pool[1:]=sorted(pool[1:],key=lambda w:(len(w[2]),w[1],random.random()))[:40]
    return known,steps

# ---------------------------------------------------------------- local coefficients (Sections 1 and 3)

def closure_tree(M,T):
    """the tree cl(T) for the leaves T, and the names of its elements in the window"""
    t=ETree(); name={}
    def build(L,par):
        if len(L)==1: name[t.new('L',par)]=('L',L[0]); return
        q,n=min((M[a,b][0],M[a,b][1]) for a,b in itertools.combinations(L,2)); y=t.new('N',par); name[y]=('N',n); g=defaultdict(list)
        for x in L:
            z=next(z for z in L if z!=x and M[min(x,z),max(x,z)][1]==n); m=M[min(x,z),max(x,z)]; g[m[2] if x<z else m[3]].append(x)
        for (i,c) in sorted(g): b=t.branch(y,c); name[b]=('B',n,i); build(g[i,c],b)
    build(list(T),None); return t,name

SYM={}
def symbols(M,T,mode):
    """The symbols of the closed subsets X of cl(T), as triples (element, component, sign).  A component stands for a map (O, p).
    mode 's': the signed closed sets (X, S).  The orientation is "the class with colour 0", and cl(T) orients a node by the class
              of its first branch in cl(T).
    mode 'n': the closed sets X with a name for one class of each bare node.  The component contains the set R of the nodes where the
              name is not the class of the first branch.  So every orientation of X occurs as an element."""
    t,name=closure_tree(M,T); typ=ecode(t,range(len(t.kind)))
    if typ not in SYM:
        SYM[typ]=[]
        for X in closed_subsets(t):
            L=canon_list(t,X); B=[n for n in L if n in bare(t,X)]
            SYM[typ]+=[(tuple(L),ecode(t,X),tuple(B),R) for r in range(len(B)+1) for R in itertools.combinations(B,r)]
    first={n:t.col[t.ch[n][0]] for n in name if t.kind[n]=='N'}
    for L,c,B,R in SYM[typ]:
        X=frozenset(name[y] for y in L)
        if mode=='s': yield ((c,tuple(L.index(n) for n in R)),X),(typ,L,R),-1 if sum(first[n] for n in R)%2 else 1
        else: yield ((c,),X,tuple((name[n],first[n]^(n in R)) for n in B)),(typ,L,R),1

def coefficients(M,v,mode):
    """element -> {component: value} for the vector v: tuple -> value"""
    C=defaultdict(Counter)
    for T,x in v.items():
        for e,j,sg in symbols(M,T,mode): C[e][j]+=sg*x
    return C

def reduce_full(S,v):
    """normal form of v modulo the space S: a linear map with kernel S"""
    p=S.p; v={k:x%p for k,x in v.items() if x%p}; out={}
    while v:
        c=min(v)
        if c in S.rows:
            q=v[c]
            for k,x in S.rows[c].items():
                y=(v.get(k,0)-q*x)%p
                if y: v[k]=y
                else: v.pop(k,None)
        else: out[c]=v.pop(c)
    return out

def closure_in(M,g,leaves,d,p,mode):
    """Let W be spanned by the orbit of g.  Returns the d-sets of the given leaves and a basis of the vectors on them that satisfy all
    conditions c(v)(e) in E.  E is spanned by the coefficients of g at the elements of the type of e, since a translate of g has the
    same coefficients at the translated elements."""
    E=defaultdict(lambda:Space(p))
    for e,c in coefficients(M,g,mode).items(): E[e[0]].add(c)
    base=list(itertools.combinations(leaves,d)); rows=[{} for _ in base]; num={}
    for i,T in enumerate(base):
        for e,c in coefficients(M,{T:1},mode).items():
            for k,x in reduce_full(E[e[0]],c).items(): rows[i][num.setdefault(e,len(num)),k]=x
    return base,kernel(rows,p)

def translates(M0,g,M,n):
    """g is a vector on the window with the data M0; all its images under embeddings of its support into the window (M, n)"""
    c,k,v=short(M0,g)
    for U in itertools.combinations(range(n),k):
        if leaf_code(M,U)==c: yield {tuple(U[i] for i in T):x for T,x in v}

def window(w):
    P=number(w); return P,meet_data(P)

def marked(w):
    """the same window, with the leaves marked by 0, 1, ..."""
    cnt=[0]
    def rec(v):
        if isinstance(v,list): return [(c,rec(x)) for c,x in v]
        cnt[0]+=1; return cnt[0]-1
    return rec(w)

def generator(M,n,d,p):
    """a random vector g; in most cases its coefficients at the small closed sets are 0"""
    sup=sorted(random.sample(range(n),random.randint(d,min(n,d+2)))); T=list(itertools.combinations(sup,d))
    if random.random()<.25: return {a:random.randrange(1,p) for a in random.sample(T,random.randint(1,min(len(T),4)))}
    drop=random.randint(0,3); num={}; cols=[]
    for a in T:
        c={}
        for e,j,sg in symbols(M,a,'s'):
            if len(e[1])<=drop: c[num.setdefault((e,j),len(num))]=sg
        cols.append(c)
    g=Counter()
    for b in kernel(cols,p):
        x=random.randrange(p)
        for i,y in b.items(): g[T[i]]=(g[T[i]]+x*y)%p
    return {a:x for a,x in g.items() if x}

def level(d,p,seed,secs,steps=80):
    """W is spanned by the orbit of g.  For all vectors v on the d-sets of a window: v in W^eq implies v in W (searched in larger windows).
    For p != 2 the program also checks that the closure with signs and the closure with named classes agree."""
    random.seed(seed); t0=time.time(); st=Counter(); left=[]
    while time.time()-t0<secs/5:
        w=new_window(random.randint(d+1,d+4)); P,M=window(w); n=len(P); g=generator(M,n,d,p)
        if not g: continue
        base,nam=closure_in(M,g,range(n),d,p,'n'); cl=Space(p)
        for b in nam: cl.add(b)
        if p!=2:
            sig=closure_in(M,g,range(n),d,p,'s')[1]; assert len(sig)==len(nam) and all(cl.has(b) for b in sig),'the two closures agree'
        known,_=search(marked(w),M,g,nam,base,d,p,steps); assert all(cl.has(b) for b in known.rows.values()),'W is contained in the closure'
        kind='closure 0' if not nam else 'closure all' if len(nam)==len(base) else 'closure proper'; ok=known.dim()==len(nam)
        st['instances']+=1; st[kind+(': W^eq = W' if ok else ': not decided')]+=1
        if not ok: left.append((w,g,nam))
    print('level',d,'over F_%d:'%p,dict(st)); out=[]; end=t0+secs
    for i,(w,g,nam) in enumerate(left):           # second pass: more steps and larger windows for the instances that are not decided
        P,M=window(w); n=len(P); base=list(itertools.combinations(range(n),d))
        known,_=search(marked(w),M,g,nam,base,d,p,10**6,1,time.time()+(end-time.time())/(len(left)-i))
        if known.dim()<len(nam): out.append((w,g,'closure',len(nam),'found',known.dim(),'of',len(base)))
    print('   second pass: not decided before',len(left),', after',len(out)); return out

def example():
    random.seed(1)
    """v = (x1,y1) + (y2,x2) with one node n and the classes x1 ~ x2, y1 ~ y2; W is spanned by the v - g(v)"""
    # window: a root r with two branches, each of them contains a node with four leaves x1 y1 y2 x2 of the colours 0 1 1 0
    four=[(0,'x'),(1,'x'),(1,'x'),(0,'x')]
    for p in (2,3):
        w=[(0,four),(0,four)]; P,M=window(w)
        v={(0,1):1,(2,3):1}; gv={(4,5):p-1,(6,7):p-1}; g=dict(v); g.update(gv)
        for mode in 'ns':
            base,K=closure_in(M,g,range(4),2,p,mode); S=Space(p)
            for b in K: S.add(b)
            print('F_%d, closure with %s: dimension %d of %d on the four leaves; it contains v: %s'%(p,'named classes' if mode=='n' else 'signs',len(K),len(base),S.has({i:v[a] for i,a in enumerate(base) if a in v})))
        big=[(0,four+[(0,'x'),(1,'x')]),(0,four+[(1,'x')])]; PP,MM=window(big); Sp=Space(p); cnt=0
        for h in translates(M,g,MM,len(PP)): Sp.add(h); cnt+=1
        print('   window with',len(PP),'leaves,',cnt,'translates of the generator; v is in their span:',Sp.has(v))
        if p==2:
            # the hidden invariant: a linear function on the span of the nu_n is the number of nodes modulo 2
            def inv(h):
                s=defaultdict(Counter)
                for (x,y),c in h.items():
                    q,n,bx,by=MM[x,y]
                    if bx[1]!=by[1]: s[n][bx[1]]+=c
                assert all((c[0]-c[1])%2==0 for c in s.values()); return sum(c[0] for c in s.values())%2
            assert all(inv(h)==0 for h in translates(M,g,MM,len(PP))); print('   hidden invariant: 0 on every translate,',inv(v),'on v')

    print('second example: g = (x0,x2) + (x2,x3) - (x1,x2), one node with the classes x1 ~ x3, x2 and a leaf x0 before it')
    for p in (2,3,5):
        w=[(0,'x'),(0,[(1,'x'),(0,'x'),(1,'x')])]; P,M=window(w); g={(0,2):1,(2,3):1,(1,2):p-1}
        base,K=closure_in(M,g,range(4),2,p,'n'); known,_=search(marked(w),M,g,K,base,2,p,400)
        print('F_%d: closure of dimension %d on the four leaves, vectors found in W: dimension %d'%(p,len(K),known.dim()))
        if p==2:
            # the linear function f: 1 on a pair in one class, the colour of the first branch on a pair in two classes
            def f(M,h): return sum(c*(1 if M[a][2][1]==M[a][3][1] else M[a][2][1]) for a,c in h.items())%2
            big=w
            for q in range(12): big=grow(big)
            PP,MM=window(big); T=list(translates(M,g,MM,len(PP))); assert T and not any(f(MM,h) for h in T)
            print('   the function f is 0 on',len(T),'translates; it is not 0 on the closure:',any(f(M,{base[i]:x for i,x in b.items()}) for b in K))

# ---------------------------------------------------------------- Section 6: d = 1

def dim1(seed,N):
    """points (block, class in Z/c, place).  Local coefficients at the points, classes, blocks and at the one-element sort."""
    random.seed(seed)
    for c in (1,2,3):
        for p in (2,3):
            st=Counter()
            for _ in range(N):
                S=[(b,random.randrange(c)) for b in range(random.randint(1,2)) for _ in range(random.randint(1,2*c))]
                g=[(b,random.randrange(c)) for b in range(random.randint(1,3)) for _ in range(random.randint(1,c+1))]
                gv=[random.randrange(p) for _ in g]
                if random.random()<.6:             # all class sums of a block equal, so that the generator is special
                    g=[(b,i) for b in range(random.randint(1,3)) for i in range(c)]; gv=[]
                    for b in range(len(g)//c): x=random.randrange(p); gv+=[x]*c
                    if random.random()<.5: g+=[(9,0),(9,0)]; gv+=[1,p-1]
                if not any(gv): continue
                def coef(pts,val):
                    C={}
                    for i,((b,k),x) in enumerate(zip(pts,val)):
                        C.setdefault(('p',i),Counter())[0]+=x; C.setdefault(('b',b),Counter())[0]+=x; C.setdefault(('*',),Counter())[0]+=x
                        for r in range(c): C.setdefault(('c',b,(k+r)%c),Counter())[r]+=x   # map number r: a -> class(a) + r
                    return C
                E=defaultdict(lambda:Space(p))
                for e,x in coef(g,gv).items(): E[e[0]].add(x)
                rows=[{} for _ in S]
                for i in range(len(S)):
                    for e,x in coef(S,[int(i==j) for j in range(len(S))]).items():
                        for k,y in reduce_full(E[e[0]],x).items(): rows[i][repr(e),k]=y
                K=kernel(rows,p)
                # certificate for "not in W": the exact description of W by class sums.  W contains the vectors a - a' with a, a' in one
                # class as soon as g is not 0, so v is in W iff its class sums are a combination of translates of those of g.
                nb=max(b for b,_ in S)+1; blocks=sorted({b for b,_ in g}); gs=[[sum(x for (b,k),x in zip(g,gv) if (b,k)==(B,i))%p for i in range(c)] for B in blocks]
                gs=[s for s in gs if any(s)]; Sp=Space(p); m=len(gs)+1; R=nb*m+m   # block b of v is block (b+1)m-1: there is room before, between and after
                for inj in itertools.combinations(range(R),len(gs)):
                    for rot in itertools.product(range(c),repeat=len(gs)):
                        Sp.add({(B,(i+r)%c):x for B,r,s in zip(inj,rot,gs) for i,x in enumerate(s)})
                bad=False
                for b in K:
                    s=Counter()
                    for i,x in b.items(): s[(S[i][0]+1)*m-1,S[i][1]]+=x
                    if not Sp.has(s): bad=True
                st['W^eq larger than W' if bad else 'equal']+=1; st['closure proper']+=0<len(K)<len(S)
            print('classes per block',c,', F_%d:'%p,dict(st))

if __name__=='__main__':
    a=sys.argv[1:]
    if a[0]=='extract': extract(int(a[1]),int(a[2])); extract(int(a[1])+1,max(10,int(a[2])//10),False)
    elif a[0]=='level':
        U=level(int(a[1]),int(a[2]),int(a[3]),float(a[4]))
        for u in U[:6]: print('   not decided:',u)
    elif a[0]=='example': example()
    elif a[0]=='dim1': dim1(int(a[1]),int(a[2]))

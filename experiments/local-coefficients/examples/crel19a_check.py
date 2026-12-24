#!/usr/bin/env python3
"""Finite tests for proof/19a-branching-main-step.md.  Python 3, no packages.

  python3 crel19a_check.py cube SEED N       Section 3: signed families, Lemmas 3.3 to 3.5, Proposition 3.6
  python3 crel19a_check.py control SEED N    the families (F3) and (F5) without the indices other than 0 and 1
  python3 crel19a_check.py span SEED N       Section 4: the identity (4.1) over F_2, F_3, F_5, with a control
  python3 crel19a_check.py relations K D     Theorem 6.3, exact, for groups that contain the stabiliser of a D-set of
                                             leaves; K = 2, 3, ... or 0 for the generic case (infinitely many branches);
                                             further arguments select types of D-sets by number
  python3 crel19a_check.py count             numbers of closed sets and of relevant orbits by level
  python3 crel19a_check.py example           the two examples at d = 2

A tree has elements of three kinds: 'L' leaf, 'N' node, 'B' branch.  The children of a node are its branches, in order;
a branch has at most one child, a leaf or a node.  Case k >= 2: every node has exactly k branches.  Case k = 0: any number.
"""
import sys, random, itertools, time
from collections import Counter, defaultdict
from functools import lru_cache
sys.setrecursionlimit(20000)

class Tree:
    def __init__(s,k): s.k=k; s.kind=[]; s.par=[]; s.ch=[]; s.root=None
    def new(s,kind,par=None,pos=None):
        i=len(s.kind); s.kind.append(kind); s.par.append(par); s.ch.append([])
        if par is None: s.root=i
        else:
            if pos is None: s.ch[par].append(i)
            else: s.ch[par].insert(pos,i)
        return i
    def copy(s):
        t=Tree(s.k); t.kind=s.kind[:]; t.par=s.par[:]; t.ch=[c[:] for c in s.ch]; t.root=s.root; return t
    def up(s,y):
        r=[]; y=s.par[y]
        while y is not None: r.append(y); y=s.par[y]
        return r
    def lt(s,y,z): return z in s.up(y)
    def below(s,z):
        r=[]; st=list(s.ch[z])
        while st: y=st.pop(); r.append(y); st+=s.ch[y]
        return r
    def meet(s,y,z):                       # y, z incomparable: node and the two branches
        a=[y]+s.up(y); b=[z]+s.up(z); sb=set(b)
        i=next(i for i,x in enumerate(a) if x in sb); n=a[i]
        return n,a[i-1],b[b.index(n)-1]
    def closure(s,S):
        S=set(S)
        while True:
            T=set(S)
            for y in S:
                if s.kind[y]=='B': T.add(s.par[y])
                if s.kind[y]=='N' and s.k: T|=set(s.ch[y])
                u=[y]+s.up(y)
                for i in range(1,len(u)):
                    if u[i] in S and s.kind[u[i]]=='N': T.add(u[i-1])
            for y,z in itertools.combinations(S,2):
                if not s.lt(y,z) and not s.lt(z,y): T|=set(s.meet(y,z))
            if T==S: return frozenset(S)
            S=T
    def closed(s,S): return s.closure(S)==frozenset(S)
    def insert_node_above(s,g,num,m):
        """new node w directly above g with m new branches; g lies in the branch with index num (0-based)"""
        p=s.par[g]; w=len(s.kind); s.kind.append('N'); s.par.append(p); s.ch.append([])
        if p is None: s.root=w
        else: s.ch[p]=[w]
        br=[s.new('B',w) for _ in range(m)]
        s.ch[br[num]]=[g]; s.par[g]=br[num]
        return w,br
    def copy_content(s,b,target,src=None):
        """copy of everything inside the branch b into the empty branch target; returns the map"""
        f={}
        def rec(y,p):
            f[y]=s.new(s.kind[y],p)
            for c in src[y]: rec(c,f[y])
        for c in src[b]: rec(c,target)
        return f

def code(t,S,y=None):
    """canonical form of the closed set S"""
    S=set(S)
    if not S: return None
    def rec(y):
        kids=[]
        def coll(z):
            for c in t.ch[z]:
                if c in S: kids.append(c)
                else: coll(c)
        coll(y)
        return (t.kind[y],)+tuple(rec(c) for c in kids)
    top=[y for y in S if not any(z in S for z in t.up(y))]
    assert len(top)==1
    return rec(top[0])
def canon_list(t,S):
    """elements of S in the canonical (depth first) order; it gives the unique isomorphism"""
    S=set(S); out=[]
    def rec(y):
        if y in S: out.append(y)
        for c in t.ch[y]: rec(c)
    if t.root is not None: rec(t.root)
    return out

def rand_tree(k,size):
    t=Tree(k); r=t.new(random.choice('LNNN'))
    def addbr(n):
        if k:
            for _ in range(k): t.new('B',n)
        else:
            for _ in range(random.choice([0,1,1,2,2,3])): t.new('B',n)
    if t.kind[r]=='N': addbr(r)
    for _ in range(50):
        if sum(1 for x in t.kind if x!='B' or not k)>=size: break
        e=[b for b in range(len(t.kind)) if t.kind[b]=='B' and not t.ch[b]]
        if not e: break
        y=t.new(random.choice('LLN'),random.choice(e))
        if t.kind[y]=='N': addbr(y)
    return t

def closed_subsets(t):
    E=[y for y in range(len(t.kind)) if t.kind[y]!='B' or not t.k]
    out=set()
    for m in range(1<<len(E)):
        S=[y for i,y in enumerate(E) if m>>i&1]
        if t.k:
            B=S+[c for y in S for c in t.ch[y]]
            if t.closed(B): out.add(frozenset(B))
        elif t.closed(S): out.add(frozenset(S))
    return list(out)

def generators(t,X):
    """list of (sort, top, X-occupied branch or None, gamma)"""
    X=set(X); G=[]
    occ=lambda b: any(y in X for y in t.below(b))
    for y in X:
        if t.kind[y]=='L': G.append(('leaf',y,None,frozenset([y])))
        if t.kind[y]=='N':
            br=[b for b in t.ch[y] if b in X]; oc=[b for b in br if occ(b)]
            if len(oc)<=1 and (t.k or len(oc)==len(br)):
                G.append(('bound' if oc else 'free',y,oc[0] if oc else None,frozenset([y]+br)))
            if not t.k:
                for b in br:
                    if not occ(b): G.append(('single' if len(br)==1 else 'multi',b,None,frozenset([b])))
    return G

def families(t0,X):
    """Section 3.2.  Returns the tree D^ and for each generator the list of (sign, partial map)"""
    t=t0.copy(); src=[c[:] for c in t0.ch]; k=t.k; fam=[]
    for (sort,g,oc,gam) in generators(t0,X):
        if sort=='leaf':
            w,br=t.insert_node_above(g,0,k or 2); x=t.new('L',br[1])
            fam.append([(1,{g:g}),(-1,{g:x})]); continue
        if sort=='multi':
            n=t0.par[g]; b1=t.new('B',n,t.ch[n].index(g)); f=t.copy_content(g,b1,src)
            idm={y:y for y in [g]+t0.below(g)}; m1={g:b1}; m1.update(f)
            fam.append([(1,idm),(-1,m1)]); continue
        n=t0.par[g] if sort=='single' else g
        C=t0.ch[n]; m=len(C); E=[t0.below(c) for c in C]
        idm={y:y for y in [n]+t0.below(n)}
        if sort=='bound':
            s=C.index(oc); w,br=t.insert_node_above(n,s,m); m1={n:w}; idb={n:n}
            for i in range(m):
                m1[C[i]]=br[i]; idb[C[i]]=C[i]
                if i!=s:
                    m1.update(t.copy_content(C[i],br[i],src)); idb.update({y:y for y in E[i]})
            fam.append([(1,idb),(-1,m1)])
        elif sort=='free':
            q,br=t.insert_node_above(n,0,max(m,1)); mq={n:q}; cp=[{y:y for y in e} for e in E]
            for i in range(m):
                mq[C[i]]=br[i]
                if i>0: cp[i]=t.copy_content(C[i],br[i],src)
                mq.update(cp[i])
            L=[(1,idm),(-1,mq)]; top=q
            for i in range(1,m):
                w,br=t.insert_node_above(top,i,m); top=w; base={n:w}
                for l in range(m):
                    base[C[l]]=br[l]
                    if l!=i: base.update(t.copy_content(C[l],br[l],src))
                a=dict(base); a.update({y:y for y in E[i]}); b=dict(base); b.update(cp[i])
                L+= [(-1,a),(1,b)]
            fam.append(L)
        else:                              # single empty branch g of n
            s=C.index(g); w,br=t.insert_node_above(n,s,m)
            b1=t.new('B',n,t.ch[n].index(g)); f=t.copy_content(g,b1,src)
            m1=dict(idm); m1[g]=b1; m1.update(f)
            base={n:w}
            for l in range(m):
                base[C[l]]=br[l]
                if l!=s: base.update(t.copy_content(C[l],br[l],src))
            a=dict(base); a.update({y:y for y in E[s]}); b=dict(base); b.update(f)
            fam.append([(1,idm),(-1,m1),(-1,a),(1,b)])
    return t,fam

def is_shift(t,X,gens,repl):
    """Definition 3.1 for the family repl (list of maps gamma -> gamma')"""
    X=set(X)
    for (sort,g,oc,gam),r in zip(gens,repl):
        a=next((z for z in t.up(g) if z in X),None)
        if sort=='leaf':
            n,b,c=t.meet(g,r[g])
            if not (a is None or t.lt(n,a)): return False
            i,j=t.ch[n].index(b),t.ch[n].index(c)
            if (i,j)!=(0,1) if t.k else i>=j: return False
        elif sort in('bound','free'):
            n1=r[g]
            if not t.lt(g,n1) or not (a is None or t.lt(n1,a)): return False
            br=next(b for b in t.ch[n1] if t.lt(g,b))
            if t.k:
                if t.ch[n1].index(br)!=(t.ch[g].index(oc) if oc is not None else 0): return False
                if [r[c] for c in t.ch[g]]!=t.ch[n1]: return False
            elif oc is not None and r[oc]!=br: return False
        else:
            n=t.par[g]; L=t.ch[n]; i=L.index(g); j=L.index(r[g])
            if not j<i or any(b in X for b in L[j:i]): return False
    return True

def cube(seed,N):
    random.seed(seed); trials=0; killed=0; stats=Counter(); sorts=Counter()
    while trials<N:
        k=random.choice([0,0,2,3,4]); t0=rand_tree(k,random.randint(1,8 if k else 9))
        subs=closed_subsets(t0); X=random.choice(subs)
        if not X: continue
        gens=generators(t0,X); t,fam=families(t0,X); D=list(range(len(t0.kind)))
        size=1
        for f in fam: size*=len(f)
        if size>600: continue
        trials+=1; stats[k]+=1
        for g in gens: sorts[g[0]]+=1
        movs=[set(f[0][1]) for f in fam]
        assert all(set(m)==mv for f,mv in zip(fam,movs) for s,m in f)
        assert all(not(a&b) for a,b in itertools.combinations(movs,2)),'Lemma 3.3'
        assert t.closed(D),'D is closed in D^'
        assert all(code(t,X)==code(t0,X) for _ in [0])
        maps=[]
        order0=canon_list(t0,D); cD=code(t0,D)
        for lam in itertools.product(*fam):
            f={y:y for y in D}; s=1
            for sg,m in lam: f.update(m); s*=sg
            im=[f[y] for y in order0]
            assert len(set(im))==len(D) and t.closed(im),'image closed'
            assert code(t,im)==cD and canon_list(t,im)==im,'Lemma 3.5'
            maps.append((s,f))
        for Y in subs:
            if X<=Y: continue
            P=Counter()
            for s,f in maps: P[frozenset(f[y] for y in Y)]+=s
            assert not any(P.values()),'Proposition 3.6 (kill)'; killed+=1
        P=Counter()
        for s,f in maps: P[frozenset(f[y] for y in X)]+=s
        repl=[f[1][1] for f in fam]
        assert is_shift(t,X,gens,repl),'shift'
        Q=Counter()
        for U in itertools.product([0,1],repeat=len(gens)):
            f={y:y for y in X}
            for u,g,r in zip(U,gens,repl):
                if u: f.update({y:r[y] for y in g[3]})
            XU=frozenset(f.values()); assert t.closed(XU) and code(t,XU)==code(t0,X),'Lemma 3.2'
            Q[XU]+=(-1)**sum(U)
        P={a:b for a,b in P.items() if b}; Q={a:b for a,b in Q.items() if b}
        assert P==Q,'Proposition 3.6 (cog)'
    print('cube: trials',trials,dict(stats),'(0 = generic); killed closed sets',killed,'; generators by sort',dict(sorts),'; no failure')

def control(seed,N):
    """the families cut down to the indices 0 and 1: which closed sets stay alive"""
    random.seed(seed); res=Counter(); trials=0
    while trials<N:
        k=random.choice([0,3]); t0=rand_tree(k,random.randint(3,8)); subs=closed_subsets(t0); X=random.choice(subs)
        gens=generators(t0,X) if X else []
        if len(gens)!=1 or gens[0][0] not in('free','single'): continue
        t,fam=families(t0,X); long=len(fam[0])>2; trials+=1; alive=0
        for Y in subs:
            if X<=Y: continue
            P=Counter()
            for s,f in fam[0][:2]: P[frozenset(f.get(y,y) for y in Y)]+=s
            alive+=any(P.values())
        res[gens[0][0],'long family' if long else 'two terms','fails' if alive else 'kills']+=1
    print('control (only the indices 0 and 1):',dict(res))

def nullspace_vector(rows,n,p):
    """random solution of the homogeneous system over F_p"""
    M=[r[:] for r in rows]; piv=[]; r=0
    for c in range(n):
        i=next((i for i in range(r,len(M)) if M[i][c]%p),None)
        if i is None: continue
        M[r],M[i]=M[i],M[r]; iv=pow(M[r][c],-1,p); M[r]=[x*iv%p for x in M[r]]
        for i in range(len(M)):
            if i!=r and M[i][c]%p: q=M[i][c]; M[i]=[(x-q*y)%p for x,y in zip(M[i],M[r])]
        piv.append(c); r+=1
        if r==len(M): break
    u=[0]*n; free=[c for c in range(n) if c not in piv]
    for c in free: u[c]=random.randrange(p)
    for i,c in enumerate(piv): u[c]=-sum(M[i][f]*u[f] for f in free)%p
    return u

def canonical(t0):
    """Section 4.1: canonical elements over the closed set Y = all of t0"""
    t=t0.copy(); k=t.k; leaf={}; node={}; br={}
    for r in range(len(t0.kind)):
        if t0.kind[r]=='B': continue
        a=t0.par[r]
        w,b=t.insert_node_above(r,0,k or 2); leaf[a]=t.new('L',b[1]); top=w
        for s in range(k or 1):
            w,b=t.insert_node_above(top,s,k or 1); node[a,s]=(w,b); top=w
    if not k:
        for n in range(len(t0.kind)):
            if t0.kind[n]!='N': continue
            for c in t0.ch[n]: br[c]=t.new('B',n,t.ch[n].index(c)+1)
            br[n]=t.new('B',n,0)
    return t,leaf,node,br

def span(seed,N):
    random.seed(seed); trials=0; nz=0; ctrl=0; fail=0; sizes=Counter(); terms=0
    while trials<N:
        k=random.choice([0,0,2,3,4]); t0=rand_tree(k,random.randint(6,12))
        subs=[S for S in closed_subsets(t0) if S]; cl=defaultdict(list)
        for S in subs: cl[code(t0,S)].append(S)
        c=random.choice(list(cl)) if random.random()<.3 else random.choice([c for c in cl if len(cl[c])==max(map(len,cl.values())) or len(cl[c])>=4] or list(cl))
        I=cl[c]; trials+=1; p=random.choice([2,3,5])
        t,leaf,node,br=canonical(t0)
        pos=[{y:i for i,y in enumerate(canon_list(t0,X))} for X in I]
        gens=[]
        for X,ps in zip(I,pos): gens.append(sorted(generators(t0,X),key=lambda g:sorted(ps[y] for y in g[3])))
        m=len(gens[0]); rows=[]
        for j in range(m):
            d=defaultdict(list)
            for i,X in enumerate(I): d[X-gens[i][j][3]].append(i)
            for v in d.values(): rows.append([1 if i in v else 0 for i in range(len(I))])
        def total(u):
            S=Counter()
            for i,X in enumerate(I):
                if not u[i]: continue
                repl=[]
                for (sort,g,oc,gam) in gens[i]:
                    if sort in('single','multi'):
                        n=t0.par[g]; L=[b for b in t0.ch[n] if b in X]; q=L.index(g)
                        repl.append({g:br[L[q-1] if q else n]}); continue
                    a=next((z for z in t0.up(g) if z in X),None)
                    if sort=='leaf': repl.append({g:leaf[a]}); continue
                    s=(t0.ch[g].index(oc) if oc is not None else 0) if k else 0
                    w,b=node[a,s]; r={g:w}
                    if k: r.update(zip(t0.ch[g],b))
                    elif oc is not None: r[oc]=b[0]
                    repl.append(r)
                assert is_shift(t,X,gens[i],repl),'canonical shift'
                for U in itertools.product([0,1],repeat=m):
                    f={y:y for y in X}
                    for uu,g,r in zip(U,gens[i],repl):
                        if uu: f.update({y:r[y] for y in g[3]})
                    XU=frozenset(f.values()); assert t.closed(XU) and code(t,XU)==c
                    S[XU]+=u[i]*(-1)**sum(U)
            return {a:b%p for a,b in S.items() if b%p}
        u=nullspace_vector(rows,len(I),p)
        assert total(u)=={X:x for X,x in zip(I,u) if x},'identity (4.1)'
        if any(u): nz+=1; sizes[sum(1 for y in I[0] if t0.kind[y]!='B' or not k)]+=1
        v=[random.randrange(p) for _ in I]
        balanced=all(sum(a*b for a,b in zip(r,v))%p==0 for r in rows)
        same=total(v)=={X:x for X,x in zip(I,v) if x}
        assert same==balanced,'control'; ctrl+=not same
    print('span: trials',trials,'; u != 0 in',nz,'; by size of X',dict(sorted(sizes.items())),'; control: (4.1) fails for',ctrl,'random vectors, exactly the unbalanced ones')

# ---------------------------------------------------------------- Theorem 6.3, exact
# a pair type is None, ('L',mask) or ('N',children); children: tuple of types (generic: all present, >= 2; k: length k with None)
def run_relations(K,d,only=()):
    def join(ch):
        ne=[x for x in ch if x is not None]
        if not ne: return None
        if len(ne)==1: return ne[0]
        return ('N',tuple(ch) if K else tuple(ne))
    @lru_cache(None)
    def restrict(t,bit):
        if t is None: return None
        if t[0]=='L': return ('L',1) if t[1]&bit else None
        return join([restrict(c,bit) for c in t[1]])
    @lru_cache(None)
    def swap(t):
        if t is None: return None
        if t[0]=='L': return ('L',(0,2,1,3)[t[1]])
        return ('N',tuple(swap(c) for c in t[1]))
    def spl(t):
        """ways to distribute t over the children of a new root: lists"""
        if K:
            if t is None: return [(None,)*K]
            r=[tuple(t if i==j else None for i in range(K)) for j in range(K)]
            return r+([t[1]] if t[0]=='N' else [])
        if t is None: return [()]
        return [(t,)]+([t[1]] if t[0]=='N' else [])
    def align(p,q):
        if K: yield tuple(zip(p,q)); return
        if not p and not q: yield (); return
        if p:
            for r in align(p[1:],q): yield ((p[0],None),)+r
        if q:
            for r in align(p,q[1:]): yield ((None,q[0]),)+r
        if p and q:
            for r in align(p[1:],q[1:]): yield ((p[0],q[0]),)+r
    def recurse(M,N,op,leafcase,ok):
        res=set(leafcase(M,N))
        for p in spl(M):
            for q in spl(N):
                for al in align(p,q):
                    al2=[z for z in al if z!=(None,None)]
                    if len(al2)<2: continue
                    if not all(ok(*z) for z in al2): continue
                    parts=[[None] if z==(None,None) else list(op(*z)) for z in al]
                    for ch in itertools.product(*parts): res.add(join(ch))
        return frozenset(res)
    @lru_cache(None)
    def comp(M,N):
        def lc(M,N):
            if all(x is None or x[0]=='L' for x in(M,N)):
                m=M[1] if M else 0; n=N[1] if N else 0
                if bool(m&2)==bool(n&1):
                    k=(m&1)|(n&2); return [('L',k) if k else None]
            return []
        if M is None and N is None: return frozenset([None])
        if restrict(M,2)!=restrict(N,1): return frozenset()
        return recurse(M,N,comp,lc,lambda a,b:restrict(a,2)==restrict(b,1))
    @lru_cache(None)
    def merge(A,C):
        rel=lambda t,m: None if t is None else (('L',m) if t[0]=='L' else ('N',tuple(rel(c,m) for c in t[1])))
        if A is None: return frozenset([rel(C,2)])
        if C is None: return frozenset([A])
        return recurse(A,C,merge,lambda M,N:[('L',3)] if M[0]==N[0]=='L' else [],lambda a,b:True)
    @lru_cache(None)
    def coin(t):
        """pairs (position in a, position in c) that coincide in T"""
        if t is None: return frozenset(),False,False
        if t[0]=='L': return (frozenset([('','')]) if t[1]==3 else frozenset()),bool(t[1]&1),bool(t[1]&2)
        r=[coin(c) for c in t[1]]; na=[x[1] for x in r]; nc=[x[2] for x in r]
        A=sum(na)>=2; C=sum(nc)>=2; s=set()
        for i,(ps,a,c) in enumerate(r):
            ia=chr(97+(i if K else sum(na[:i]))) ; ic=chr(97+(i if K else sum(nc[:i])))
            for x,y in ps: s.add((ia+x if A else x, ic+y if C else y))
            if A and C and a and c and not K: s.add((ia+'^',ic+'^'))
        if A and C: s.add(('',''))
        return frozenset(s),any(na),any(nc)
    eq=lru_cache(None)(lambda t: frozenset(x for x,y in coin(t)[0] if x==y))
    @lru_cache(None)
    def shapes(n):
        if n==1: return [('L',1)]
        out=[]
        def seqs(n,parts):
            if parts==0:
                if n==0: yield ()
                return
            for a in range(0 if K else 1,n+1):
                for x in (shapes(a) if a and a<N0 else ([None] if a==0 else [])):
                    for r in seqs(n-a,parts-1): yield (x,)+r
        N0=n
        for parts in ([K] if K else range(2,n+1)):
            for s in seqs(n,parts):
                if sum(x is not None for x in s)>=2: out.append(('N',s))
        return out
    def positions(t,p=''):
        if t[0]=='L': return [p]
        out=[p]
        for i,c in enumerate(t[1]):
            if c is None: continue
            q=p+chr(97+i)
            if not K: out.append(q+'^')
            out+=positions(c,q)
        return out
    def is_closed(S):
        base=lambda x:x.rstrip('^')
        for x in S:
            if x.endswith('^') and base(x)[:-1] not in S: return False
        for x in S:
            for y in S:
                bx,by=base(x),base(y)
                if y!=x and not y.endswith('^') and bx.startswith(by) and len(bx)>len(by):
                    if not K and bx[:len(by)+1]+'^' not in S: return False
                if not bx.startswith(by) and not by.startswith(bx):
                    i=0
                    while bx[i]==by[i]: i+=1
                    if bx[:i] not in S: return False
                    if not K and (bx[:i+1]+'^' not in S or by[:i+1]+'^' not in S): return False
        return True
    tot=0
    for num,A in enumerate(shapes(d),1):
        if only and num not in only: continue
        t0=time.time(); types=merge(A,A); pos=positions(A)
        cl=[S for S in (frozenset(p for i,p in enumerate(pos) if m>>i&1) for m in range(1<<len(pos))) if is_closed(S)]
        E={t:eq(t) for t in types}
        assert set(E.values())==set(cl),'the sets of common positions are the closed sets'
        byset=defaultdict(list); bad=0
        for t in types: byset[E[t]].append(t)
        target={Y:frozenset(t for t in types if E[t]>=Y) for Y in cl}
        for R in types:
            Y=E[R]; T=target[Y]; S={R,swap(R)}; fr=list(S); gens=list(S)
            while fr and len(S)<len(T):
                t=fr.pop()
                for g in gens:
                    new=comp(t,g)-S; S|=new; fr.extend(new)
                    if len(S)>=len(T): break
            assert S<=T
            bad+=len(S)!=len(T)
        jbad=0
        for Y1,Y2 in itertools.combinations(cl,2):
            if not any(E[t]==Y1&Y2 for a in byset[Y1] for b in byset[Y2] for t in comp(a,b)):
                jbad+=1
        tot+=1
        print('K',K or 'generic','d',d,'shape',num,'of',len(shapes(d)),'pair types',len(types),'closed subsets',len(cl),'relations not of the form "same Y":',bad,'bad joins',jbad,'%.1fs'%(time.time()-t0),flush=True)

def count():
    for k in (2,3,4,0):
        t=[0,1]
        for l in range(2,5):
            if k:
                # contents: each of k branches empty (0) or of level a >= 1
                tot=0
                def rec(i,s,occ):
                    nonlocal_tot=0
                    if i==k: return 1 if s+max(0,2-occ)==l else 0
                    r=rec(i+1,s,occ)
                    for a in range(1,l):
                        if s+a<=l: r+=t[a]*rec(i+1,s+a,occ+1)
                    return r
                t.append(rec(0,0,0))
            else:
                s=[0]+[t[a]+(a==1) for a in range(1,l)]      # a branch: empty has level 1
                seq=lambda n,p: (1 if n==0 else 0) if p==0 else sum(s[a]*seq(n-a,p-1) for a in range(1,min(n,l-1)+1))
                t.append((1 if l==2 else 0)+seq(l-1,1)+sum(seq(l,p) for p in range(2,l+1)))
        print('k =',k or 'generic','orbits of closed sets of level exactly 1, 2, 3, 4:',t[1:],'; relevant orbits with >= 2 elements at d = 1, 2, 3, 4:',[sum(t[1:i+1]) for i in range(1,5)])

def example():
    # k = 3, node orbit, one leaf in each branch
    for k in (3,0):
        t0=Tree(k); n=t0.new('N'); b=[t0.new('B',n) for _ in range(3 if k else 2)]; x=[t0.new('L',c) for c in b]
        X=frozenset([n]+b) if k else frozenset([n,b[0]])
        t,fam=families(t0,X); assert len(fam)==1
        names={n:'n'}; names.update({c:'b%d'%(i+1) for i,c in enumerate(b)}); names.update({c:'x%d'%(i+1) for i,c in enumerate(x)})
        print('k =',k or 'generic','X =',sorted(names[y] for y in X))
        for s,f in fam[0]: print('  sign','%+d'%s,{names[y]:names.get(f[y],'#%d'%f[y]) for y in f if t0.kind[y]!='B' or not k})
        for Y in closed_subsets(t0):
            P=Counter()
            for s,f in fam[0]: P[frozenset(f[y] for y in Y)]+=s
            z=not any(P.values()); assert z==(not X<=Y)
        print('  killed: exactly the closed subsets of D that do not contain X')

if __name__=='__main__':
    a=sys.argv
    if a[1]=='cube': cube(int(a[2]),int(a[3]))
    elif a[1]=='control': control(int(a[2]),int(a[3]))
    elif a[1]=='span': span(int(a[2]),int(a[3]))
    elif a[1]=='relations': run_relations(int(a[2]),int(a[3]),set(map(int,a[4:])))   # K D [numbers of the types of D-sets]
    elif a[1]=='count': count()
    elif a[1]=='example': example()

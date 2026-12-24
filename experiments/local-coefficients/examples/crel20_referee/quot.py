"""d = 2, exact: all G-invariant equivalence relations on the two orbits of pairs, all G-maps to the quotients, and the complete test
'v in W^eq' for the vector and the space W of Section 2.2, over F_2, F_3, F_5."""
import itertools,time
from collections import defaultdict,Counter
from lev import code,add,red
def trees(n):
    """plane trees with n leaves, with class patterns; a tree is 'x' or a tuple of (colour, tree), first colour 0"""
    if n==1: return ['x']
    out=[]
    def comps(n,k):
        if k==1: yield (n,); return
        for i in range(1,n-k+2):
            for r in comps(n-i,k-1): yield (i,)+r
    for k in range(2,n+1):
        for c in comps(n,k):
            for ch in itertools.product(*(TR[i] for i in c)):
                for col in itertools.product((0,1),repeat=k-1): out.append(tuple(zip((0,)+col,ch)))
    return out
TR={}
for n in range(1,7): TR[n]=trees(n)
def table(t):
    P=[]
    def rec(v,path):
        if v=='x': P.append(path); return
        for i,(c,x) in enumerate(v): rec(x,path+((i,c),))
    rec(t,()); n=len(P); Q=[[None]*n for _ in range(n)]; R=[[0]*n for _ in range(n)]
    for i in range(n):
        for j in range(i+1,n):
            q=next(q for q in range(99) if P[i][q]!=P[j][q]); Q[i][j]=q; R[i][j]=int(P[i][q][1]==P[j][q][1])
    return Q,R
t0=time.time(); TY={}; orb={}
def typ(tb,a,b,cache):
    k=(a,b)
    if k not in cache:
        U=sorted(set(a)|set(b)); c=(code(tb,U),tuple(U.index(i) for i in a),tuple(U.index(i) for i in b)); cache[k]=TY.setdefault(c,len(TY)); orb[cache[k]]=(tb[1][a[0]][a[1]],tb[1][b[0]][b[1]])
    return cache[k]
TRI=set()     # (type(a,b), type(b,c), type(a,c))
for n in range(2,7):
    PR=list(itertools.combinations(range(n),2))
    trip=[(a,b,c) for a,b,c in itertools.product(PR,repeat=3) if len(set(a+b+c))==n]
    for t in TR[n]:
        tb=table(t); ca={}
        for a,b,c in trip: TRI.add((typ(tb,a,b,ca),typ(tb,b,c,ca),typ(tb,a,c,ca)))
print('orbits of ordered pairs of pairs:',len(TY),'; triangles',len(TRI),'; %.0f s'%(time.time()-t0))
inv={}
for c,i in TY.items(): inv[i]=TY[(c[0],c[2],c[1])]
idt={o:next(i for c,i in TY.items() if c[1]==c[2] and orb[i]==(o,o)) for o in (0,1)}     # orbit 0: different classes, 1: one class
byo={o:[t for t in TRI if all(orb[x]==(o,o) for x in t)] for o in (0,1)}
def generate(gen,o):
    S=set(gen)|{idt[o]}|{inv[x] for x in gen}
    while True:
        N={z for x,y,z in byo[o] if x in S and y in S}
        if N<=S: return frozenset(S)
        S|=N
EQ={}
for o in (0,1):
    prim={generate([i],o) for i in orb if orb[i]==(o,o)}; allr=set(prim)|{frozenset([idt[o]])}
    while True:
        new={generate(a|b,o) for a in allr for b in prim}-allr
        if not new: break
        allr|=new
    EQ[o]=sorted(allr,key=len); print('orbit','xRy' if o else 'not xRy',': number of invariant equivalence relations',len(allr),'sizes',[len(r) for r in EQ[o]])
# G-maps p: O_s -> O_o/~ as full sets of types (a,b) with b in p(a)
bys=defaultdict(list)
for x,y,z in TRI: bys[orb[x][0],orb[x][1],orb[z][1]].append((x,y,z))
Zs=[]
for o in (0,1):
    for r in EQ[o]:
        maps=set()
        for s in (0,1):
            for w in orb:
                if orb[w]!=(s,o): continue
                # all b,b' with (a,b),(a,b') of type w are equivalent
                if any(x==w and z==w and y not in r for x,y,z in bys[s,o,o]): continue
                full=frozenset({z for x,y,z in bys[s,o,o] if x==w and y in r}); maps.add((s,full))
        maps=sorted(maps,key=lambda m:(m[0],sorted(m[1]))); eq={}
        for i,(s,f) in enumerate(maps):
            for j,(s2,f2) in enumerate(maps): eq[i,j]=frozenset(z for x,y,z in bys[s,o,s2] if x in f and inv[y] in f2)
        Zs.append((o,r,maps,eq))
print('numbers of G-maps from the orbits to the quotients:',[len(m) for _,_,m,_ in Zs])
def coeffs(tb,v,Z):
    """all local coefficients of v at the elements of the quotient Z where one of them is not trivially 0"""
    o,r,maps,eq=Z; ca={}
    for i,(s,f) in enumerate(maps):
        for a0 in v:
            if tb[1][a0[0]][a0[1]]!=s: continue
            c=Counter()
            for j,(s2,f2) in enumerate(maps):
                for a,x in v.items():
                    if tb[1][a[0]][a[1]]==s2 and typ(tb,a0,a,ca) in eq[i,j]: c[j]+=x
            yield (i,a0),dict(c)
# W of Section 2.2: generators up to G
gens=[(table(((0,'x'),(0,'x'))),{(0,1):1})]
for n in (3,4):
    for t in TR[n]:
        tb=table(t)
        for a,b in itertools.permutations(itertools.combinations(range(n),2),2):
            if len(set(a+b))<n or tb[1][a[0]][a[1]] or tb[1][b[0]][b[1]]: continue
            # same meet, and the first entries lie in one class
            U=sorted(set(a+b)); Q,R=tb; lo=min(a[0],b[0]); q=min(Q[i][j] for i in U for j in U if i<j)
            if Q[a[0]][a[1]]!=q or Q[b[0]][b[1]]!=q: continue
            i,j=sorted((a[0],b[0]))
            if i==j or Q[i][j]>q or R[i][j]: gens.append((tb,{a:1,b:-1}))
four=((0,'x'),(1,'x'),(1,'x'),(0,'x'))
v={(0,1):1,(2,3):1}; tv=table(four); gens.append((table(((0,four),(0,four))),{(0,1):1,(2,3):1,(4,5):-1,(6,7):-1}))
print('generators of W up to G:',len(gens))
for p in (2,3,5):
    fail=[]; 
    for k,Z in enumerate(Zs):
        E={}
        for tb,g in gens:
            for z,c in coeffs(tb,g,Z): add(E,c,p)
        for z,c in coeffs(tv,v,Z):
            if red(E,{a:x%p for a,x in c.items() if x%p},p): fail.append((k,c,len(E)))
    print('F_%d: v in W^eq:'%p,not fail,'; quotients where the condition fails:',sorted({(k,'orbit %d'%Zs[k][0],'%d classes of types'%len(Zs[k][1])) for k,c,e in fail}))

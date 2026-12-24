"""second pass: as found() in lev.py, with a pool of short vectors of W that earlier windows gave.  pool.py D P SEED SECS LIMIT : the instances of 'lev.py rand', and
those that lev.found leaves open after 2 s get up to LIMIT s here.  pool.py hand"""
import sys,time
from lev import *
def short(tb,v):
    s=sorted({i for T in v for i in T}); pos={x:i for i,x in enumerate(s)}; return code(tb,s),len(s),tuple(sorted((tuple(pos[i] for i in T),x) for T,x in v.items()))
def found2(L,g,d,p,target,secs,N):
    base=list(itertools.combinations(range(len(L)),d)); num={T:i for i,T in enumerate(base)}; known={}; t0=time.time(); pool=[short(table(L),g)]; w=0
    while len(known)<target and time.time()-t0<secs:
        w+=1; W=extend(L,random.randint(*N)); tb=table(W); loc={W.index(x):i for i,x in enumerate(L)}; rows={}; use=pool[:1]+random.sample(pool[1:],min(len(pool)-1,8)); by=defaultdict(list)
        for c,k,v in use: by[k].append((c,v))
        for k in by:
            for U in itertools.combinations(range(len(W)),k):
                cu=code(tb,U)
                for c,G in by[k]:
                    if c!=cu: continue
                    v={}
                    for T,x in G:
                        V=tuple(U[i] for i in T); v[(1,num[tuple(loc[i] for i in V)]) if all(i in loc for i in V) else (0,V)]=x
                    add(rows,v,p)
        for c,v in rows.items():
            if c[0]==1: add(known,{k[1]:x for k,x in v.items()},p)
            if len(v)<=4:
                inv={i:x for x,i in loc.items()}; u={(k[1] if k[0]==0 else tuple(inv[i] for i in base[k[1]])):x for k,x in v.items()}; s=short(tb,u)
                if s[1]<=d+2 and s not in pool: pool.append(s)
        pool[1:]=sorted(pool[1:],key=lambda s:(len(s[2]),s[1],random.random()))[:60]
    return len(known),w
if __name__=='__main__':
    if sys.argv[1]=='hand':
        random.seed(3)
        for name,p,d,w,g in INST[:2]:
            L=tree_leaves(w); base,K=signed_closure(L,g,d,p); print(name,'closure',len(K),'found',found2(L,g,d,p,len(K),50,(9,14)))
        sys.exit()
    d,p,seed,secs,lim=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]),float(sys.argv[4]),float(sys.argv[5]); random.seed(seed); t0=time.time(); st=Counter(); op=[]
    while time.time()-t0<secs:
        L=extend([(),((Fr(1),random.choice([Fr(1),Fr(1,2)])),)],random.randint(d+1,d+3)); sup=sorted(random.sample(range(len(L)),random.randint(d,min(len(L),d+2))))
        T=list(itertools.combinations(sup,d)); g={a:random.randrange(1,p) for a in random.sample(T,random.randint(min(2,len(T)),min(len(T),5)))}
        base,K=signed_closure(L,g,d,p); f=found(L,g,d,p,len(K),1,(11,14) if d==2 else (9,11)); st['instances']+=1
        if f[0]<len(K):
            st['second pass']+=1; f=found2(L,g,d,p,len(K),lim,(9,13) if d==2 else (8,11)); assert f[0]<=len(K)
            if f[0]<len(K): st['open']+=1; op.append((len(K),f[0],len(base),code(table(L),range(len(L))),g))
    print('d',d,'F_%d'%p,'seed',seed,dict(st))
    for o in op[:4]: print('   open:',o)

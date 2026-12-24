import random,sys
from collections import Counter
import crel18a_check as c
rng=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); h=Counter()
orig=c.nullvec; last={}
def nv(rows,k,p,r):
    x,d=orig(rows,k,p,r); last['u']=any(x); return x,d
c.nullvec=nv
oc=c.canon; 
for _ in range(n):
    sizes={}
    def canon(T,X,_s=sizes):
        o,t=oc(T,X); _s['last']=len(X); return o,t
    c.canon=canon
    r,d,a=c.test_span(rng,rng.randint(7,12),rng.choice((2,3,5)),4)
    assert r
    if a: h[sizes['last']]+=1
print('nonzero balanced u by |X|:',dict(sorted(h.items())))

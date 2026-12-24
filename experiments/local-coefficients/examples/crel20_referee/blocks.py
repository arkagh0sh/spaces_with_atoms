"""Example 6.2: invariant equivalence relations on the points of B_p, from the orbits of pairs and triples; and the 'third point' step."""
import itertools
def run(p):
    # a pair a<b (positions) is of type ('s',i) (one block, class difference i) or 'd'; all triples x<y<z
    ty=[('s',i) for i in range(p)]+['d']; tri=[]
    for i,j in itertools.product(range(p),repeat=2): tri.append((('s',i),('s',j),('s',(i+j)%p)))
    for i in range(p): tri+=[(('s',i),'d','d'),('d',('s',i),'d')]
    tri.append(('d','d','d'))
    def gen(S):
        S=set(S)
        while True:
            N={t[k] for t in tri for k in range(3) if all(t[l] in S for l in range(3) if l!=k)}
            if N<=S: return frozenset(S)
            S|=N
    rel={gen([t]) for t in ty}|{frozenset()}
    # one third point: is x>y with chi(y)-chi(x)=i, i.e. increasing type -i, connected by ONE point c whose pairs with x and y have increasing type i ?
    one=[i for i in range(1,p) if not any((t[k]==('s',-i%p)) and all(t[l]==('s',i) for l in range(3) if l!=k) for t in tri for k in range(3))]
    print('p',p,'relations:',sorted(len(r) for r in rel),'; i for which one third point is not enough:',one)
for p in (2,3,5,7): run(p)

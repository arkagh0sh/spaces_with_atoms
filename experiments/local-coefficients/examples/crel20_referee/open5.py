"""the instances (d = 2, char F != 2) that crel20_check.py left open in the rerun, with the search of pool.py"""
from pool import *
random.seed(5)
for p,w,g in [(3,[(1,X),(1,X),(1,[(0,[(1,X),(0,X)]),(1,X)])],{(3,4):1,(2,4):2,(2,3):1,(0,4):2}),
 (5,[(0,X),(1,[(1,X),(1,X)]),(1,[(1,X),(0,[(0,X),(0,X)])])],{(0,4):2,(0,1):4,(0,5):4,(1,5):3,(1,4):3,(4,5):4}),
 (5,[(0,[(1,[(1,X),(1,X)]),(0,X)]),(1,[(0,X),(1,X)])],{(2,4):3,(0,2):1,(1,4):2,(0,1):1})]:
    L=tree_leaves(w); base,K=signed_closure(L,g,2,p); print('F_%d closure'%p,len(K),'of',len(base),'; found (dimension, windows)',found2(L,g,2,p,len(K),60,(9,14)))

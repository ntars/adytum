S=sparse([1 0;0 2]); S(2,2)=0; result=[nnz(S), double(issparse(S))];

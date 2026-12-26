A=sparse([1 0;0 1]); B=sparse([0 2;3 0]); M=A*B; result=[nnz(M), double(issparse(M))];

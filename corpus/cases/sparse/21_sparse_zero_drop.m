A=sparse([1 0;0 2]); B=sparse([-1 0;0 -2]); M=A+B; result=[nnz(M), double(issparse(M))];

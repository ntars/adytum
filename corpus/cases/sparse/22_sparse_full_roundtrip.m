A=sparse([1 0 2; 0 3 0]); B=sparse(full(A)); result=[double(isequal(full(A),full(B))), nnz(B)];

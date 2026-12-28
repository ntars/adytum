S = sparse([1 0; 0 2]); S(1,2) = 5;
result = nnz(S);

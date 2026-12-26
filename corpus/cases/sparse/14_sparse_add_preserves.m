A=sparse([1 0;0 2]); B=sparse([0 1;1 0]); M=A+B; result = double(issparse(M));

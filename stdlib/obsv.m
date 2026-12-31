function O = obsv(A, C)
% OBSV  Observability matrix [C; C*A; ...; C*A^(n-1)].
n = size(A, 1);
O = C;
M = C;
for k = 1:n-1
    M = M * A;
    O = [O; M];
end
end

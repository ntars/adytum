function C = ctrb(A, B)
% CTRB  Controllability matrix [B A*B ... A^(n-1)*B].
n = size(A, 1);
C = B;
M = B;
for k = 1:n-1
    M = A * M;
    C = [C, M];
end
end

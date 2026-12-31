function X = lyap(A, Q)
% LYAP  Solve continuous Lyapunov equation A*X + X*A' + Q = 0.
X = sylvester(A, A.', -Q);
end

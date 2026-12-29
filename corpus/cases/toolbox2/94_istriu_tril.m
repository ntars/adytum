A = [1 2; 0 3]; B = [1 0; 2 3]; result = double([istriu(A), istril(B), isdiag(eye(2))]);

function x = lsqminnorm(A, B)
% LSQMINNORM  Minimum-norm least-squares solution via pseudo-inverse.
x = pinv(A) * B;
end

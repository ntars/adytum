function B = padarray(A, padsize, padval)
% PADARRAY  Pad A with padval on all sides by padsize = [pr pc].
if nargin < 3
    padval = 0;
end
pr = padsize(1);
pc = padsize(2);
[m, n] = size(A);
B = zeros(m + 2 * pr, n + 2 * pc) + padval;
B(pr + 1:pr + m, pc + 1:pc + n) = A;
end

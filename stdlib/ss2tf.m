function [num, den] = ss2tf(A, B, C, D, iu)
% SS2TF  Convert state-space system to transfer function (input iu).
if nargin < 5 || isempty(iu)
    iu = 1;
end
B = B(:, iu);
C = C(1, :);
n = size(A, 1);
den = poly(A);
if D(1, iu) == 0
    num = poly(A - B * C) - den;
else
    num = D(1, iu) * den + (poly(A - B * C) - den);
end
% strip leading zeros up to length of den
while numel(num) > 1 && abs(num(1)) < 1e-12
    num = num(2:end);
end
end

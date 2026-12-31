function h = stepz(b, a, n)
% STEPZ  Step response of a digital filter.
if nargin < 3 || isempty(n), n = 20; end
x = ones(n, 1);
h = filter(b, a, x);
end

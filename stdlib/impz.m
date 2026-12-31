function h = impz(b, a, n)
% IMPZ  Impulse response of a digital filter.
if nargin < 3 || isempty(n), n = 20; end
x = zeros(n, 1); x(1) = 1;
h = filter(b, a, x);
end

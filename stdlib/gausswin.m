function w = gausswin(n, alpha)
% GAUSSWIN  Gaussian window.
if nargin < 2, alpha = 2.5; end
if n == 1
    w = 1;
    return;
end
m = (n - 1) / 2;
k = (0:n-1)' - m;
w = exp(-0.5 * (alpha * k / m).^2);
end

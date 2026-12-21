function y = fftshift(x)
% Swaps halves of a vector (or quadrants of a matrix), MATLAB-compatible.
n = numel(x);
m = ceil(n / 2);
y = reshape([x(m+1:end) x(1:m)], size(x));
end

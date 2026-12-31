function y = upsample(x, n)
% UPSAMPLE  Insert n-1 zeros after each sample.
x = x(:);
if nargin < 2, n = 2; end
y = zeros(numel(x) * n, 1);
y(1:n:end) = x;
end

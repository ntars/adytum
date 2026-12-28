function y = trimmean(x, p)
% TRIMMEAN  Mean after discarding the top and bottom p percent.
x = sort(x(:));
n = numel(x);
k = floor(n * p / 200);
if k > 0
    x = x(k + 1:n - k);
end
y = mean(x);
end

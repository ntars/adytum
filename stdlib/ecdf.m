function [f, x] = ecdf(y)
% ECDF  Empirical cumulative distribution function.
% [f,x] = ecdf(y) returns the unique sorted sample values x and the
% empirical CDF f evaluated there (f(i) = mean(y <= x(i))). With a single
% output, ecdf(y) returns a function handle that evaluates the ECDF at any
% query point.
y = y(:);
n = numel(y);
if n == 0
  f = [];
  x = [];
  return;
end
xs = sort(y);
u = zeros(0, 1);
cnt = zeros(0, 1);
for i = 1:n
  if isempty(u) || xs(i) ~= u(end)
    u(end + 1, 1) = xs(i);
    cnt(end + 1, 1) = 1;
  else
    cnt(end) = cnt(end) + 1;
  end
end
x = u;
f = cumsum(cnt) / n;
if nargout <= 1
  f = @(t) ecdf_eval(t, y);
end
end

function v = ecdf_eval(t, y)
v = zeros(size(t));
for i = 1:numel(t)
  v(i) = sum(y <= t(i)) / numel(y);
end
end

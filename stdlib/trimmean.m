function y = trimmean(x, p, flag)
% TRIMMEAN  Mean after discarding p percent of values (p/2 from each end).
%   k = round(n*p/200) by default; flag 'floor' uses floor instead.
if nargin < 2 || isempty(p), p = 0; end
if nargin < 3 || isempty(flag), flag = 'round'; end
x = x(:);
x = x(~isnan(x));
x = sort(x);
n = numel(x);
if strcmpi(char(flag), 'floor')
    k = floor(n * p / 200);
else
    k = round(n * p / 200);
end
if 2 * k >= n
    y = mean(x);
    return;
end
if k > 0
    x = x(k + 1:n - k);
end
y = mean(x);
end

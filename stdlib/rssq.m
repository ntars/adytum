function y = rssq(x, dim)
% RSSQ  Root-sum-of-squares level.
% y = rssq(x) collapses vectors to a scalar and computes column-wise RSS
% for matrices; y = rssq(x, dim) operates along dimension dim.
xd = double(x);
if isempty(xd)
    y = 0;
    return;
end
if nargin < 2 || isempty(dim)
    if isvector(xd)
        y = sqrt(sum(xd(:).^2));
        return;
    end
    dim = 1;
end
y = sqrt(sum(abs(xd).^2, dim));
end

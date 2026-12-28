function out = accumarray(subs, vals)
% ACCUMARRAY  Sum values into bins given positive integer subscripts (1-D).
subs = subs(:);
vals = vals(:);
n = max(subs);
out = zeros(n, 1);
for k = 1:numel(subs)
    out(subs(k)) = out(subs(k)) + vals(k);
end
end

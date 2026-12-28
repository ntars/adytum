function e = entropy(x)
% ENTROPY  Shannon entropy (bits) of nonnegative counts or weights.
p = x(:) / sum(x(:));
p = p(p > 0);
e = -sum(p .* log2(p));
end

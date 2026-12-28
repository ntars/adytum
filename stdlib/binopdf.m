function y = binopdf(k, n, p)
% BINOPDF  Binomial probability mass function.
y = zeros(size(k));
for i = 1:numel(k)
    if k(i) >= 0 && k(i) <= n && k(i) == floor(k(i))
        y(i) = nchoosek(n, k(i)) * p ^ k(i) * (1 - p) ^ (n - k(i));
    end
end
end

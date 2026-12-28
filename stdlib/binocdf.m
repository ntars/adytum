function y = binocdf(k, n, p)
% BINOCDF  Binomial cumulative distribution function.
y = zeros(size(k));
for i = 1:numel(k)
    s = 0;
    for j = 0:floor(k(i))
        s = s + binopdf(j, n, p);
    end
    y(i) = s;
end
end

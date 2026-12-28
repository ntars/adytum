function y = geopdf(k, p)
% GEOPDF  Geometric probability mass function (number of trials up to the first success).
y = zeros(size(k));
for i = 1:numel(k)
    if k(i) >= 1 && k(i) == floor(k(i))
        y(i) = p * (1 - p) ^ (k(i) - 1);
    end
end
end

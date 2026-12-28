function y = geocdf(k, p)
% GEOCDF  Geometric cumulative distribution function.
y = zeros(size(k));
for i = 1:numel(k)
    if k(i) >= 1
        y(i) = 1 - (1 - p) ^ floor(k(i));
    end
end
end

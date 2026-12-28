function y = unifpdf(x, a, b)
% UNIFPDF  Continuous uniform density on [a, b].
y = zeros(size(x));
for k = 1:numel(x)
    if x(k) >= a && x(k) <= b
        y(k) = 1 / (b - a);
    end
end
end

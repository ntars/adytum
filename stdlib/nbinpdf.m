function y = nbinpdf(x, r, p)
% NBINPDF  Negative binomial probability density.
y = zeros(size(x));
for i = 1:numel(x)
    k = x(i);
    if k < 0 || k ~= fix(k)
        continue;
    end
    if p == 1
        if k == 0, y(i) = 1; end
        continue;
    end
    y(i) = exp(gammaln(k + r) - gammaln(k + 1) - gammaln(r) + r * log(p) + k * log(1 - p));
end
end

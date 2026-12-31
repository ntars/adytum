function y = psi(x)
% PSI  Digamma function (derivative of log gamma), vectorized.
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if z <= 0 && z == fix(z)
        y(k) = NaN;
        continue;
    end
    res = 0;
    while real(z) < 12
        res = res - 1 / z;
        z = z + 1;
    end
    inv = 1 / z;
    inv2 = inv * inv;
    y(k) = res + log(z) - 0.5 * inv - inv2 * (1/12 - inv2 * (1/120 - inv2 * (1/252 - inv2 * (1/240 - inv2 / 132))));
end
end

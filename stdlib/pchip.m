function yi = pchip(x, y, xi)
% PCHIP  Shape-preserving piecewise cubic Hermite interpolation.
x = x(:)';
y = y(:)';
n = numel(x);
h = diff(x);
delta = diff(y) ./ h;
d = zeros(1, n);
if n == 2
    d(1) = delta(1);
    d(2) = delta(1);
else
    for i = 2:n - 1
        if delta(i - 1) * delta(i) > 0
            w1 = 2 * h(i) + h(i - 1);
            w2 = h(i) + 2 * h(i - 1);
            d(i) = (w1 + w2) / (w1 / delta(i - 1) + w2 / delta(i));
        else
            d(i) = 0;
        end
    end
    d(1) = ((2 * h(1) + h(2)) * delta(1) - h(1) * delta(2)) / (h(1) + h(2));
    if sign(d(1)) ~= sign(delta(1))
        d(1) = 0;
    elseif abs(d(1)) > 3 * abs(delta(1))
        d(1) = 3 * delta(1);
    end
    d(n) = ((2 * h(n - 1) + h(n - 2)) * delta(n - 1) - h(n - 1) * delta(n - 2)) / (h(n - 1) + h(n - 2));
    if sign(d(n)) ~= sign(delta(n - 1))
        d(n) = 0;
    elseif abs(d(n)) > 3 * abs(delta(n - 1))
        d(n) = 3 * delta(n - 1);
    end
end
xi = xi(:)';
yi = zeros(size(xi));
for k = 1:numel(xi)
    v = xi(k);
    i = find(x <= v, 1, 'last');
    if isempty(i)
        i = 1;
    end
    i = max(1, min(n - 1, i));
    t = (v - x(i)) / h(i);
    h00 = 2 * t^3 - 3 * t^2 + 1;
    h10 = t^3 - 2 * t^2 + t;
    h01 = -2 * t^3 + 3 * t^2;
    h11 = t^3 - t^2;
    yi(k) = h00 * y(i) + h10 * h(i) * d(i) + h01 * y(i + 1) + h11 * h(i) * d(i + 1);
end
end

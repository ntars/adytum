function yi = spline(x, y, xi)
% SPLINE  Natural cubic spline interpolation of (x, y) at points xi.
    x = x(:)'; y = y(:)';
    n = numel(x);
    if n == 2
        yi = interp1(x, y, xi);
        return;
    end
    h = diff(x);
    A = zeros(n, n);
    b = zeros(n, 1);
    A(1, 1) = 1;
    A(n, n) = 1;
    for i = 2:n - 1
        A(i, i - 1) = h(i - 1);
        A(i, i) = 2 * (h(i - 1) + h(i));
        A(i, i + 1) = h(i);
        b(i) = 6 * ((y(i + 1) - y(i)) / h(i) - (y(i) - y(i - 1)) / h(i - 1));
    end
    M = A \ b;
    xi = xi(:)';
    yi = zeros(size(xi));
    for k = 1:numel(xi)
        xq = xi(k);
        i = find(x <= xq, 1, 'last');
        if isempty(i)
            i = 1;
        end
        i = max(1, min(n - 1, i));
        hi = x(i + 1) - x(i);
        a = (x(i + 1) - xq) / hi;
        c = (xq - x(i)) / hi;
        yi(k) = M(i) * hi^2 / 6 * (a^3 - a) + ...
                M(i + 1) * hi^2 / 6 * (c^3 - c) + ...
                y(i) * a + y(i + 1) * c;
    end
end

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
    if n == 3
        M = (2 / (h(1) + h(2))) * ((y(3) - y(2)) / h(2) - (y(2) - y(1)) / h(1));
        M = [M; M; M];
    else
        % Not-a-knot end conditions (MATLAB spline convention).
        A(1, 1) = h(2);
        A(1, 2) = -(h(1) + h(2));
        A(1, 3) = h(1);
        b(1) = 0;
        for i = 2:n - 1
            A(i, i - 1) = h(i - 1);
            A(i, i) = 2 * (h(i - 1) + h(i));
            A(i, i + 1) = h(i);
            b(i) = 6 * ((y(i + 1) - y(i)) / h(i) - (y(i) - y(i - 1)) / h(i - 1));
        end
        A(n, n - 2) = -h(n - 1);
        A(n, n - 1) = h(n - 1) + h(n - 2);
        A(n, n) = -h(n - 2);
        b(n) = 0;
        M = A \ b;
    end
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

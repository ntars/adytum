function y = cosint(x)
% COSINT  Cosine integral Ci(x) for positive x.
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if z <= 0
        y(k) = NaN;
    elseif z <= 8
        s = 0.5772156649015329 + log(z);
        t = -z^2 / 4;
        s = s + t;
        for n = 2:120
            t = -t * (z^2) * (n - 1) / (2 * n^2 * (2*n - 1));
            s = s + t;
            if abs(t) < 1e-17 * max(1, abs(s))
                break;
            end
        end
        y(k) = s;
    else
        y(k) = sin(z) / z * (1 - 2/z^2 + 24/z^4) - cos(z) / z^2 * (1 - 6/z^2 + 120/z^4);
    end
end
end

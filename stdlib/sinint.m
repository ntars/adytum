function y = sinint(x)
% SININT  Sine integral Si(x).
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if abs(z) < 1e-12
        y(k) = 0;
    elseif abs(z) <= 8
        t = z;
        s = z;
        for n = 1:120
            t = -t * (z^2) * (2*n - 1) / (2*n * (2*n + 1)^2);
            s = s + t;
            if abs(t) < 1e-17 * max(1, abs(s))
                break;
            end
        end
        y(k) = s;
    else
        y(k) = sign(z) * pi / 2 - cos(z) / z * (1 - 2/z^2 + 24/z^4) - sin(z) / z^2 * (1 - 6/z^2 + 120/z^4);
    end
end
end

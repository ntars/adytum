function y = erfinv(x)
% ERFINV  Inverse error function (Winitzki initial guess + Newton steps).
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if isnan(z) || z > 1 || z < -1
        y(k) = NaN;
    elseif z == 1
        y(k) = Inf;
    elseif z == -1
        y(k) = -Inf;
    elseif z == 0
        y(k) = 0;
    else
        a = 0.147;
        lz = log(1 - z^2);
        t1 = 2 / (pi * a) + lz / 2;
        w = sign(z) * sqrt(sqrt(t1^2 - lz / a) - t1);
        for it = 1:5
            err = erf(w) - z;
            w = w - err / (2 / sqrt(pi) * exp(-w^2));
        end
        y(k) = w;
    end
end
end

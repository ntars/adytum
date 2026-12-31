function [S, C] = fresnel(z)
% FRESNEL  Fresnel integrals S(z) and C(z) via convergent series.
S = zeros(size(z));
C = zeros(size(z));
for k = 1:numel(z)
    x = z(k);
    a = pi / 2;
    ts = a * x^3 / 3;
    s = ts;
    for n = 1:80
        ts = -ts * a^2 * x^4 * (4*n - 1) / ((2*n) * (2*n + 1) * (4*n + 3));
        s = s + ts;
        if abs(ts) < 1e-17 * max(1, abs(s)), break; end
    end
    tc = x;
    c = tc;
    for n = 1:80
        tc = -tc * a^2 * x^4 * (4*n - 3) / ((2*n - 1) * (2*n) * (4*n + 1));
        c = c + tc;
        if abs(tc) < 1e-17 * max(1, abs(c)), break; end
    end
    S(k) = s;
    C(k) = c;
end
end

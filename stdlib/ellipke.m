function [K, E] = ellipke(m, tol)
% ELLIPKE  Complete elliptic integrals K(m) and E(m) via AGM.
if nargin < 2 || isempty(tol), tol = 1e-12; end
K = zeros(size(m));
E = zeros(size(m));
for idx = 1:numel(m)
    mm = m(idx);
    if mm < 0 || mm >= 1
        K(idx) = NaN; E(idx) = NaN;
        continue;
    end
    a = 1;
    b = sqrt(1 - mm);
    c = sqrt(mm);
    sum = 0.5 * c * c;
    pow = 1;
    for it = 1:50
        a1 = 0.5 * (a + b);
        b1 = sqrt(a * b);
        c1 = 0.5 * (a - b);
        sum = sum + pow * c1 * c1;
        pow = 2 * pow;
        a = a1; b = b1; c = c1;
        if abs(c) < tol
            break;
        end
    end
    K(idx) = pi / (2 * a);
    E(idx) = K(idx) * (1 - sum);
end
end

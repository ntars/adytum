function y = besseli(nu, z)
% BESSELI  Modified Bessel function of the first kind I_nu(z).
y = zeros(size(z));
for k = 1:numel(z)
    zz = z(k);
    term = (zz / 2).^nu / gamma(nu + 1);
    s = term;
    for n = 1:80
        term = term * (zz * zz / 4) / (n * (n + nu));
        s = s + term;
        if abs(term) < 1e-16 * max(1, abs(s))
            break;
        end
    end
    y(k) = s;
end
end

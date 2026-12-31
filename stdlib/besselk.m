function y = besselk(nu, z)
% BESSELK  Modified Bessel function of the second kind K_nu(z) (integral form).
y = zeros(size(z));
for k = 1:numel(z)
    zz = z(k);
    if zz <= 0
        y(k) = Inf;
        continue;
    end
    y(k) = integral(@(t) exp(-zz * cosh(t)) .* cosh(nu * t), 0, 60);
end
end

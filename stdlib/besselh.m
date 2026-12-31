function H = besselh(nu, k, z)
% BESSELH  Hankel function H1/H2 = J_nu(z) +/- i Y_nu(z).
if k == 1
    H = complex(besselj(nu, z), bessely(nu, z));
elseif k == 2
    H = complex(besselj(nu, z), -bessely(nu, z));
else
    error('Adytum:InvalidArgument', 'besselh: kind must be 1 or 2');
end
end

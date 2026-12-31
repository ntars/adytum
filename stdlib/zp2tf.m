function [num, den] = zp2tf(z, p, k)
% ZP2TF  Convert zeros, poles, gain to transfer function polynomials.
num = k * poly(z(:).');
den = poly(p(:).');
if isempty(z)
    num = k;
end
end

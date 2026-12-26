function y = sinc(x)
% SINC  Normalized sinc: sin(pi*x)/(pi*x), with sinc(0) = 1.
    y = ones(size(x));
    nz = (x ~= 0);
    y(nz) = sin(pi * x(nz)) ./ (pi * x(nz));
end

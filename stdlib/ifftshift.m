function y = ifftshift(x)
% IFFTSHIFT  Inverse of fftshift (for odd lengths the two differ).
    n = numel(x);
    m = floor(n / 2);
    y = reshape([x(m+1:end) x(1:m)], size(x));
end

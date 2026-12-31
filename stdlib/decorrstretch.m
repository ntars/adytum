function B = decorrstretch(A)
% DECORRSTRETCH  Decorrelate the bands of a multiband image.
%   B = decorrstretch(A) applies a symmetric whitening transform to the
%   bands of A (an M-by-N-by-C numeric array), then restores each band's
%   original mean and standard deviation. For full-rank band statistics,
%   the output bands have zero correlation while keeping the per-band
%   means and variances of A. A 2-D (single-band) image is returned
%   unchanged. Numeric classes are preserved; integer outputs are rounded
%   and clamped to the class range.
if nargin ~= 1
    error('Adytum:InvalidArgument', 'decorrstretch: expects one input image');
end
if ~isnumeric(A) || isempty(A)
    error('Adytum:InvalidArgument', 'decorrstretch: A must be a nonempty numeric array');
end
if ndims(A) > 3
    error('Adytum:InvalidArgument', 'decorrstretch: A must be a 2-D or 3-D array');
end
sz = size(A);
D = double(A);
if any(~isfinite(D(:)))
    error('Adytum:InvalidArgument', 'decorrstretch: A must contain only finite values');
end
if ndims(A) == 2 || sz(3) == 1
    B = A;
    return;
end
C = sz(3);
N = sz(1) * sz(2);
X = reshape(D, N, C);
mu = mean(X, 1);
Xc = X - repmat(mu, N, 1);
covm = (Xc' * Xc) / N;
[V, E] = eig(covm);
lam = diag(E);
lmax = max(abs(lam));
if lmax <= 0
    B = A;
    return;
end
invsqrt = zeros(C, 1);
tol = 1e-12 * max(1, lmax);
for k = 1:C
    if lam(k) > tol
        invsqrt(k) = 1 / sqrt(lam(k));
    else
        invsqrt(k) = 0;
    end
end
W = V * diag(invsqrt) * V';
Y = Xc * W;
Z = zeros(N, C);
for k = 1:C
    sd = sqrt(max(covm(k, k), 0));
    Z(:, k) = mu(k) + sd * Y(:, k);
end
out = reshape(Z, sz);
cls = class(A);
if strcmp(cls, 'double')
    B = out;
elseif strcmp(cls, 'single')
    B = single(out);
elseif strcmp(cls, 'uint8')
    B = uint8(min(max(round(out), 0), 255));
elseif strcmp(cls, 'uint16')
    B = uint16(min(max(round(out), 0), 65535));
elseif strcmp(cls, 'int8')
    B = int8(min(max(round(out), -128), 127));
elseif strcmp(cls, 'int16')
    B = int16(min(max(round(out), -32768), 32767));
elseif strcmp(cls, 'int32')
    B = int32(min(max(round(out), -2147483648), 2147483647));
else
    B = out;
end
end

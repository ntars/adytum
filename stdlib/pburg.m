function [pxx, f] = pburg(x, p, nfft, fs)
% PBURG  Autoregressive power spectral density estimate (Burg method).
%   [PXX, F] = PBURG(X, P, NFFT, FS) estimates the PSD of the vector X
%   using an order-P autoregressive model fitted by Burg's method
%   (forward-backward reflection coefficients with Levinson updates).
%   Defaults: P = 4, NFFT = 256, FS = 1. For real X, PXX is the one-sided
%   PSD (length floor(NFFT/2)+1, factor 2 except DC/Nyquist) evaluated at
%   F = (0:floor(NFFT/2))'*FS/NFFT; for complex X, PXX is the two-sided
%   PSD (length NFFT) on the fftshifted frequency grid. Both outputs are
%   column vectors. The noise variance is the mean squared final forward
%   prediction error.
if nargin < 1
    error('Adytum:InvalidArgument', 'pburg: X is required');
end
if ~isnumeric(x) || isempty(x) || ndims(x) > 2 || ~isvector(x)
    error('Adytum:InvalidArgument', 'pburg: X must be a nonempty numeric vector');
end
x = x(:);
if any(~isfinite(double(x)))
    error('Adytum:InvalidArgument', 'pburg: X must contain only finite values');
end
N = numel(x);
if N < 2
    error('Adytum:InvalidArgument', 'pburg: X must have at least two samples');
end
if nargin < 2 || isempty(p)
    p = 4;
end
if ~isnumeric(p) || numel(p) ~= 1 || ~isreal(p) || p < 1 || p ~= floor(p)
    error('Adytum:InvalidArgument', 'pburg: P must be a positive integer');
end
p = double(p);
if p >= N
    error('Adytum:InvalidArgument', 'pburg: P must be smaller than the signal length');
end
if nargin < 3 || isempty(nfft)
    nfft = 256;
end
if ~isnumeric(nfft) || numel(nfft) ~= 1 || ~isreal(nfft) || nfft < 1 || nfft ~= floor(nfft)
    error('Adytum:InvalidArgument', 'pburg: NFFT must be a positive integer');
end
nfft = double(nfft);
if nargin < 4 || isempty(fs)
    fs = 1;
end
if ~isnumeric(fs) || numel(fs) ~= 1 || ~isreal(fs) || ~isfinite(fs) || fs <= 0
    error('Adytum:InvalidArgument', 'pburg: FS must be a positive scalar');
end
fs = double(fs);
x = double(x);
a = 1;
for q = 0:p - 1
    L = N - q;
    f = zeros(L, 1);
    b = zeros(L, 1);
    for j = 1:L
        n = q + j;
        sf = 0;
        sb = 0;
        for i = 0:q
            sf = sf + a(i + 1) * x(n - i);
            sb = sb + conj(a(i + 1)) * x(n - q + i);
        end
        f(j) = sf;
        b(j) = sb;
    end
    num = 0;
    den = 0;
    for j = 1:L - 1
        num = num + f(j + 1) * conj(b(j));
        den = den + abs(f(j + 1)) ^ 2 + abs(b(j)) ^ 2;
    end
    if den == 0
        k = 0;
    else
        k = -2 * num / den;
    end
    oldlen = numel(a);
    anew = zeros(1, oldlen + 1);
    anew(1) = 1;
    for j = 1:oldlen
        if j < oldlen
            prev = a(j + 1);
        else
            prev = 0;
        end
        anew(j + 1) = prev + k * conj(a(oldlen - j + 1));
    end
    a = anew;
end
L = N - p;
ef = zeros(L, 1);
for j = 1:L
    n = p + j;
    sf = 0;
    for i = 0:p
        sf = sf + a(i + 1) * x(n - i);
    end
    ef(j) = sf;
end
e2 = sum(abs(ef) .^ 2) / numel(ef);
[pxx, f] = ar_psd(a, e2, nfft, fs, isreal(x));
end

function [pxx, f] = ar_psd(a, e2, nfft, fs, isrealx)
p = numel(a) - 1;
if isrealx
    nf = floor(nfft / 2) + 1;
    f = (0:nf - 1).' * fs / nfft;
    pxx = zeros(nf, 1);
    for k = 1:nf
        w = 2 * pi * (k - 1) / nfft;
        z = exp(-1i * w);
        A = 0;
        for j = 0:p
            A = A + a(j + 1) * z ^ j;
        end
        P = e2 / abs(A) ^ 2;
        if k == 1 || (mod(nfft, 2) == 0 && k == nf)
            pxx(k) = P / fs;
        else
            pxx(k) = 2 * P / fs;
        end
    end
else
    nneg = floor(nfft / 2);
    npos = nfft - nneg;
    f = ((-nneg):(npos - 1)).' * fs / nfft;
    pxx = zeros(nfft, 1);
    for k = 1:nfft
        w = 2 * pi * (k - 1 - nneg) / nfft;
        z = exp(-1i * w);
        A = 0;
        for j = 0:p
            A = A + a(j + 1) * z ^ j;
        end
        pxx(k) = e2 / abs(A) ^ 2 / fs;
    end
end
end

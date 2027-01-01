function [pxx, f] = pcov(x, p, nfft, fs)
% PCOV  Autoregressive power spectral density estimate (covariance method).
%   [PXX, F] = PCOV(X, P, NFFT, FS) fits an order-P forward AR model by
%   the covariance method: the normal equations use the data covariance
%   R(i,j) = sum_{n=P+1}^{N} x(n-i)*conj(x(n-j)) for lags i,j = 0..P,
%   giving a = -R(1:P,1:P) \\ R(1:P,0). The noise variance is the mean
%   squared residual over the N-P equations. PXX and F follow the same
%   one-sided (real X) / two-sided fftshifted (complex X) conventions as
%   PBURG; defaults P = 4, NFFT = 256, FS = 1.
if nargin < 1
    error('Adytum:InvalidArgument', 'pcov: X is required');
end
if ~isnumeric(x) || isempty(x) || ndims(x) > 2 || ~isvector(x)
    error('Adytum:InvalidArgument', 'pcov: X must be a nonempty numeric vector');
end
x = x(:);
if any(~isfinite(double(x)))
    error('Adytum:InvalidArgument', 'pcov: X must contain only finite values');
end
N = numel(x);
if N < 2
    error('Adytum:InvalidArgument', 'pcov: X must have at least two samples');
end
if nargin < 2 || isempty(p)
    p = 4;
end
if ~isnumeric(p) || numel(p) ~= 1 || ~isreal(p) || p < 1 || p ~= floor(p)
    error('Adytum:InvalidArgument', 'pcov: P must be a positive integer');
end
p = double(p);
if p >= N
    error('Adytum:InvalidArgument', 'pcov: P must be smaller than the signal length');
end
if nargin < 3 || isempty(nfft)
    nfft = 256;
end
if ~isnumeric(nfft) || numel(nfft) ~= 1 || ~isreal(nfft) || nfft < 1 || nfft ~= floor(nfft)
    error('Adytum:InvalidArgument', 'pcov: NFFT must be a positive integer');
end
nfft = double(nfft);
if nargin < 4 || isempty(fs)
    fs = 1;
end
if ~isnumeric(fs) || numel(fs) ~= 1 || ~isreal(fs) || ~isfinite(fs) || fs <= 0
    error('Adytum:InvalidArgument', 'pcov: FS must be a positive scalar');
end
fs = double(fs);
x = double(x);
R = zeros(p + 1, p + 1);
for i = 0:p
    for j = 0:p
        s = 0;
        for n = p + 1:N
            s = s + x(n - i) * conj(x(n - j));
        end
        R(i + 1, j + 1) = s;
    end
end
Ra = R(2:p + 1, 2:p + 1);
r = R(2:p + 1, 1);
if rcond(Ra) < 1e-12
    error('Adytum:SingularMatrix', 'pcov: covariance matrix is singular');
end
a = -(Ra \ r);
a = [1; a];
e = zeros(N - p, 1);
for n = p + 1:N
    s = x(n);
    for i = 1:p
        s = s + a(i + 1) * x(n - i);
    end
    e(n - p) = s;
end
e2 = sum(abs(e) .^ 2) / numel(e);
[pxx, f] = ar_psd(a.', e2, nfft, fs, isreal(x));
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

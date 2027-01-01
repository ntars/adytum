function [pxx, f] = pmtm(x, nw, nfft, fs)
% PMTM  Thomson multitaper power spectral density estimate.
%   [PXX, F] = PMTM(X, NW, NFFT, FS) estimates the PSD of the vector X
%   with K = max(1,floor(2*NW-1)) discrete prolate spheroidal (Slepian)
%   tapers obtained from the leading eigenvectors of the symmetric
%   tridiagonal concentration matrix. Each unit-norm taper produces an
%   eigenspectrum |FFT(v.*x, NFFT)|^2; the K eigenspectra are averaged
%   with equal weights and normalized as a two-sided PSD divided by FS,
%   then doubled (except DC/Nyquist) for one-sided output when X is real.
%   Defaults: NW = 4, NFFT = max(256, numel(X)), FS = 1. Outputs are
%   column vectors; complex X returns the two-sided fftshifted spectrum.
if nargin < 1
    error('Adytum:InvalidArgument', 'pmtm: X is required');
end
if ~isnumeric(x) || isempty(x) || ndims(x) > 2 || ~isvector(x)
    error('Adytum:InvalidArgument', 'pmtm: X must be a nonempty numeric vector');
end
x = x(:);
if any(~isfinite(double(x)))
    error('Adytum:InvalidArgument', 'pmtm: X must contain only finite values');
end
N = numel(x);
if nargin < 2 || isempty(nw)
    nw = 4;
end
if ~isnumeric(nw) || numel(nw) ~= 1 || ~isreal(nw) || ~isfinite(nw) || nw <= 0
    error('Adytum:InvalidArgument', 'pmtm: NW must be a positive scalar');
end
nw = double(nw);
if nargin < 3 || isempty(nfft)
    nfft = max(256, N);
end
if ~isnumeric(nfft) || numel(nfft) ~= 1 || ~isreal(nfft) || nfft < 1 || nfft ~= floor(nfft)
    error('Adytum:InvalidArgument', 'pmtm: NFFT must be a positive integer');
end
nfft = double(nfft);
if nargin < 4 || isempty(fs)
    fs = 1;
end
if ~isnumeric(fs) || numel(fs) ~= 1 || ~isreal(fs) || ~isfinite(fs) || fs <= 0
    error('Adytum:InvalidArgument', 'pmtm: FS must be a positive scalar');
end
fs = double(fs);
x = double(x);
K = floor(2 * nw - 1);
if K < 1
    K = 1;
end
if K > N
    K = N;
end
d = zeros(N, 1);
for n = 1:N
    d(n) = ((N - 1 - 2 * (n - 1)) / 2) ^ 2;
end
T = diag(d);
for n = 1:N - 1
    ev = n * (N - n) / 2;
    T(n, n + 1) = ev;
    T(n + 1, n) = ev;
end
[V, D] = eig(T);
[lam, idx] = sort(real(diag(D)), 'descend');
V = V(:, idx);
Vt = zeros(K, N);
for k = 1:K
    v = real(V(:, k));
    nrm = norm(v);
    if nrm > 0
        v = v / nrm;
    end
    Vt(k, :) = v.';
end
Fsum = zeros(nfft, 1);
for k = 1:K
    y = Vt(k, :).' .* x;
    Y = fft(y, nfft);
    Y = Y(:);
    Fsum = Fsum + abs(Y) .^ 2;
end
Ptwo = Fsum / (K * fs);
if isreal(x)
    nf = floor(nfft / 2) + 1;
    f = (0:nf - 1).' * fs / nfft;
    pxx = zeros(nf, 1);
    for k = 1:nf
        if k == 1 || (mod(nfft, 2) == 0 && k == nf)
            pxx(k) = Ptwo(k);
        else
            pxx(k) = 2 * Ptwo(k);
        end
    end
else
    nneg = floor(nfft / 2);
    npos = nfft - nneg;
    f = ((-nneg):(npos - 1)).' * fs / nfft;
    Pshift = fftshift(Ptwo);
    pxx = Pshift(:);
end
end

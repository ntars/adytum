function [pxx, f] = plomb(x, t, f)
% PLOMB  Lomb-Scargle power spectral density estimate.
%   [PXX, F] = plomb(X) computes the Lomb-Scargle PSD of the vector X at
%   unit sample spacing, on the default frequency grid 0:0.5/N:0.5.
%   PXX = plomb(X, FS) samples X at rate FS (time t = (0:N-1)/FS).
%   PXX = plomb(X, T) uses the sample times in T (strictly increasing).
%   PXX = plomb(X, T, F) or plomb(X, FS, F) evaluates the PSD at the
%   nonnegative frequencies F. Centering X and applying the Scargle phase
%   offset tau where tan(2*omega*tau) = sum(sin(2*omega*T))/sum(cos(2*omega*T)),
%   the one-sided PSD is pxx = dt * [(sum y cos)^2 / sum cos^2 +
%   (sum y sin)^2 / sum sin^2] with y = X - mean(X) and dt the mean
%   sample spacing (1/FS when FS is given).
if nargin < 1
    error('Adytum:InvalidArgument', 'plomb: X is required');
end
if ~isnumeric(x) || isempty(x) || ndims(x) > 2 || ~isvector(x)
    error('Adytum:InvalidArgument', 'plomb: X must be a numeric vector');
end
if any(~isfinite(double(x(:))))
    error('Adytum:InvalidArgument', 'plomb: X must contain only finite values');
end
x = double(x(:))';
N = numel(x);
if N < 2
    error('Adytum:InvalidArgument', 'plomb: X must contain at least two samples');
end
if nargin < 2 || isempty(t)
    tv = 0:N - 1;
    dt = 1;
else
    if ~isnumeric(t) || isempty(t) || any(~isfinite(double(t(:))))
        error('Adytum:InvalidArgument', 'plomb: T must be a finite numeric vector or positive FS');
    end
    t = double(t(:))';
    if numel(t) == 1
        fs = t;
        if fs <= 0
            error('Adytum:InvalidArgument', 'plomb: FS must be positive');
        end
        tv = (0:N - 1) / fs;
        dt = 1 / fs;
    else
        if numel(t) ~= N
            error('Adytum:InvalidArgument', 'plomb: T must have the same length as X');
        end
        if any(diff(t) <= 0)
            error('Adytum:InvalidArgument', 'plomb: T must be strictly increasing');
        end
        tv = t;
        dt = (tv(end) - tv(1)) / (N - 1);
    end
end
f_given = false;
f_sz = [1, 0];
if nargin < 3 || isempty(f)
    fmax = 0.5 / dt;
    nf = floor(N / 2) + 1;
    fv = linspace(0, fmax, nf);
    f = fv;
else
    f_given = true;
    if ~isnumeric(f) || isempty(f) || ndims(f) > 2 || ~isvector(f)
        error('Adytum:InvalidArgument', 'plomb: F must be a nonempty numeric vector');
    end
    if any(~isfinite(double(f(:)))) || any(double(f(:)) < 0)
        error('Adytum:InvalidArgument', 'plomb: F must contain finite nonnegative values');
    end
    f_sz = size(f);
    fv = double(f(:))';
    f = fv;
end
y = x - mean(x);
pxx = zeros(1, numel(fv));
for k = 1:numel(fv)
    fk = fv(k);
    if fk <= 0
        pxx(k) = 0;
        continue;
    end
    w = 2 * pi * fk;
    arg = w * tv;
    tau = atan2(sum(sin(2 * arg)), sum(cos(2 * arg))) / (2 * w);
    phase = w * (tv - tau);
    cw = cos(phase);
    sw = sin(phase);
    C = sum(y .* cw);
    S = sum(y .* sw);
    CC = sum(cw .^ 2);
    SS = sum(sw .^ 2);
    term = 0;
    if CC > 1e-15
        term = term + C ^ 2 / CC;
    end
    if SS > 1e-15
        term = term + S ^ 2 / SS;
    end
    pxx(k) = dt * term;
end
if f_given
    pxx = reshape(pxx, f_sz);
    f = reshape(fv, f_sz);
end
end

function [r, k] = rlocus(sys, k)
% RLOCUS  Root locus of a SISO system (headless plot).
%   RLOCUS(SYS) plots the locus of closed-loop poles as the loop gain k
%   varies from 0 to infinity.  [R, K] = RLOCUS(SYS, K) evaluates the
%   closed-loop roots of DEN(s) + k*NUM(s) at the gains K and returns R as
%   a numel(K)-by-numel(DEN)-1 matrix of roots (one row per gain).  With no
%   output arguments the branches, open-loop poles (x) and zeros (o) are
%   drawn in the current headless figure.  SYS may be tf, ss, zpk or pid.
if nargin < 1
    error('Adytum:InvalidArgument', 'rlocus: expected a system descriptor');
end
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'rlocus: expected a system descriptor');
end
[num, den] = rl_nd(sys);
num = num(:).';
den = den(:).';
while numel(num) > 1 && num(1) == 0
    num = num(2:end);
end
while numel(den) > 1 && den(1) == 0
    den = den(2:end);
end
if isempty(den) || den(1) == 0
    error('Adytum:InvalidArgument', 'rlocus: denominator must be nonzero');
end
n = max(numel(num), numel(den)) - 1;
num_p = zeros(1, n + 1);
den_p = zeros(1, n + 1);
num_p(n + 2 - numel(num):end) = num;
den_p(n + 2 - numel(den):end) = den;
if nargin < 2 || isempty(k)
    if all(num == 0)
        scale = 1;
    else
        scale = max(abs(den)) / max(abs(num));
        if ~isfinite(scale) || scale <= 0
            scale = 1;
        end
    end
    k = [0, logspace(-3, 4, 199)] * scale;
else
    if ~isnumeric(k) || isempty(k) || ~isvector(k) || ~isreal(k)
        error('Adytum:InvalidArgument', 'rlocus: gains must be a real numeric vector');
    end
    if any(~isfinite(k)) || any(k < 0)
        error('Adytum:InvalidArgument', 'rlocus: gains must be finite and nonnegative');
    end
    k = double(k(:));
end
k = double(k(:));
nk = numel(k);
r = zeros(nk, n);
if n > 0
    for i = 1:nk
        poly = den_p + k(i) * num_p;
        rr = roots(poly);
        for j = 1:min(n, numel(rr))
            r(i, j) = rr(j);
        end
    end
end
if nargout == 0
    figure;
    drew = false;
    for j = 1:n
        if ~drew
            plot(real(r(:, j)), imag(r(:, j)), '-');
            hold on;
            drew = true;
        else
            plot(real(r(:, j)), imag(r(:, j)), '-');
        end
    end
    z = zero(sys);
    p = pole(sys);
    if ~isempty(z)
        plot(real(z(:)), imag(z(:)), 'o');
        hold on;
        drew = true;
    end
    if ~isempty(p)
        plot(real(p(:)), imag(p(:)), 'x');
        hold on;
        drew = true;
    end
    if ~drew
        plot([0 0], [0 0], '-');
    end
    grid on;
    title('Root Locus');
    xlabel('Real Axis');
    ylabel('Imaginary Axis');
    hold off;
    clear r k;
end
end

function [num, den] = rl_nd(sys)
tp = sys.Type;
if strcmp(tp, 'tf')
    num = sys.Num;
    den = sys.Den;
elseif strcmp(tp, 'zpk')
    [num, den] = zp2tf(sys.Z, sys.P, sys.K);
elseif strcmp(tp, 'ss')
    [num, den] = ss2tf(sys.A, sys.B, sys.C, sys.D, 1);
elseif strcmp(tp, 'pid')
    t = tf(sys);
    num = t.Num;
    den = t.Den;
else
    error('Adytum:InvalidArgument', 'rlocus: unsupported system type');
end
if ~isnumeric(num) || ~isnumeric(den) || isempty(den)
    error('Adytum:InvalidArgument', 'rlocus: invalid system numerator or denominator');
end
if any(~isfinite(num)) || any(~isfinite(den))
    error('Adytum:InvalidArgument', 'rlocus: coefficients must be finite');
end
end

function sys = minreal(sys, tol)
% MINREAL  Cancel common poles/zeros of a tf descriptor.
if nargin < 2 || isempty(tol), tol = 1e-6; end
if ~(isstruct(sys) && isfield(sys, 'Type') && strcmp(sys.Type, 'tf'))
    error('Adytum:InvalidArgument', 'minreal: expected a tf descriptor');
end
num = sys.Num;
den = sys.Den;
n = num(:).';
d = den(:).';
while numel(n) > 1 && abs(n(1)) < 1e-15, n = n(2:end); end
while numel(d) > 1 && abs(d(1)) < 1e-15, d = d(2:end); end
k = n(1) / d(1);
n = n / n(1);
d = d / d(1);
z = roots(n);
p = roots(d);
keepz = true(size(z));
keepp = true(size(p));
for i = 1:numel(z)
    best = 0; bestd = tol;
    for j = 1:numel(p)
        if keepp(j)
            dd = abs(z(i) - p(j));
            if dd < bestd
                bestd = dd; best = j;
            end
        end
    end
    if best > 0
        keepz(i) = false;
        keepp(best) = false;
    end
end
zr = z(keepz);
pr = p(keepp);
if isempty(zr)
    nn = k;
else
    nn = k * poly(zr);
end
if isempty(pr)
    dd = 1;
else
    dd = real(poly(pr));
    if max(abs(imag(poly(pr)))) < 1e-12
        dd = real(poly(pr));
    end
end
sys = tf(nn, dd);
end

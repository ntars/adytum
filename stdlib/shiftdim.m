function [b, nshifts] = shiftdim(a, n)
% SHIFTDIM  Shift dimensions: no argument drops leading singleton dims;
% positive n shifts left (circular), negative n shifts right (adds
% leading singletons).
sz = size(a);
d = numel(sz);
if nargin < 2
    k = 0;
    while k < d && sz(k + 1) == 1
        k = k + 1;
    end
    ns = sz(k + 1:end);
    if isempty(ns)
        ns = 1;
    end
    b = reshape(a, ns);
    nshifts = k;
    return;
end
if n == 0
    b = a;
    nshifts = 0;
    return;
end
if n > 0
    m = mod(n, d);
    if m == 0
        b = a;
    else
        b = permute(a, [m + 1:d, 1:m]);
    end
    nshifts = m;
else
    m = -n;
    b = reshape(a, [ones(1, m), sz]);
    nshifts = -m;
end
end

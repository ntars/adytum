function [index, quants] = quantiz(sig, partition, codebook)
% QUANTIZ  Quantize a signal using a partition and codebook.
% [index, quants] = quantiz(sig, partition, codebook) returns zero-based
% indices 0..numel(partition) and the corresponding codebook values.
% A sample equal to a partition boundary stays in the lower interval.
s = double(sig);
part = double(partition(:));
cb = double(codebook(:));
if numel(cb) ~= numel(part) + 1
    error('Adytum:InvalidArgument', 'quantiz: codebook must have length(partition)+1');
end
if numel(part) > 1 && any(diff(part) <= 0)
    error('Adytum:InvalidArgument', 'quantiz: partition must be strictly increasing');
end
sz = size(s);
v = s(:);
n = numel(v);
idx = zeros(n, 1);
q = zeros(n, 1);
for k = 1:n
    j = 0;
    for m = 1:numel(part)
        if v(k) > part(m)
            j = j + 1;
        end
    end
    idx(k) = j;
    q(k) = cb(j + 1);
end
if isscalar(s)
    index = idx(1);
    if nargout > 1
        quants = q(1);
    end
else
    index = reshape(idx, sz);
    if nargout > 1
        quants = reshape(q, sz);
    end
end
end

function [pks, locs] = findpeaks(y)
% FINDPEAKS  Local maxima of a vector.
y = y(:).';
n = numel(y);
pks = [];
locs = [];
for k = 2:n-1
    if y(k) > y(k - 1) && y(k) >= y(k + 1)
        pks(end + 1) = y(k);
        locs(end + 1) = k;
    end
end
end

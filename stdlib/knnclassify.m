function label = knnclassify(sample, training, group, k)
% KNNCLASSIFY  k-nearest-neighbour classification (Euclidean, majority vote).
if nargin < 4 || isempty(k), k = 1; end
m = size(sample, 1);
label = zeros(m, 1);
for i = 1:m
    d = zeros(size(training, 1), 1);
    for j = 1:size(training, 1)
        d(j) = norm(sample(i, :) - training(j, :));
    end
    [ds, idx] = sort(d);
    kk = min(k, numel(idx));
    votes = group(idx(1:kk));
    % majority vote (ties -> smallest label)
    vals = unique(votes);
    best = vals(1);
    bestc = 0;
    for v = 1:numel(vals)
        c = sum(votes == vals(v));
        if c > bestc
            bestc = c;
            best = vals(v);
        end
    end
    label(i) = best;
end
end

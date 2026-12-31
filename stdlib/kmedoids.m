function [idx, C] = kmedoids(X, k, maxiter)
% KMEDOIDS  k-medoids clustering (PAM-style alternating medoid choice).
if nargin < 3 || isempty(maxiter), maxiter = 50; end
n = size(X, 1);
% greedy init: first medoid is row 1, next is farthest from chosen
med = zeros(k, 1);
med(1) = 1;
for j = 2:k
    best = 1; bd = -1;
    for i = 1:n
        dmin = Inf;
        for m = 1:j-1
            d = norm(X(i, :) - X(med(m), :));
            if d < dmin, dmin = d; end
        end
        if dmin > bd
            bd = dmin; best = i;
        end
    end
    med(j) = best;
end
idx = zeros(n, 1);
for it = 1:maxiter
    for i = 1:n
        best = 1; bd = Inf;
        for m = 1:k
            d = norm(X(i, :) - X(med(m), :));
            if d < bd, bd = d; best = m; end
        end
        idx(i) = best;
    end
    newmed = med;
    changed = false;
    for m = 1:k
        members = find(idx == m);
        if isempty(members), continue; end
        best = med(m); bd = Inf;
        for a = 1:numel(members)
            tot = 0;
            for b = 1:numel(members)
                tot = tot + norm(X(members(a), :) - X(members(b), :));
            end
            if tot < bd
                bd = tot; best = members(a);
            end
        end
        if best ~= med(m)
            newmed(m) = best;
            changed = true;
        end
    end
    med = newmed;
    if ~changed, break; end
end
C = X(med, :);
end

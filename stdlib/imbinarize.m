function B = imbinarize(A, level)
% IMBINARIZE  Binarize an image using Otsu threshold (or given level).
if nargin < 2
    v = A(:);
    lo = min(v); hi = max(v);
    best = 0; bestT = (lo + hi) / 2;
    for k = 1:99
        t = lo + (hi - lo) * k / 100;
        w0 = sum(v <= t); w1 = numel(v) - w0;
        if w0 == 0 || w1 == 0, continue; end
        m0 = mean(v(v <= t)); m1 = mean(v(v > t));
        between = w0 * w1 * (m0 - m1)^2;
        if between > best
            best = between; bestT = t;
        end
    end
    level = bestT;
end
B = A > level;
end

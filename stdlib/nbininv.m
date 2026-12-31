function k = nbininv(pp, r, p)
% NBININV  Inverse negative binomial cumulative distribution.
k = zeros(size(pp));
for i = 1:numel(pp)
    target = pp(i);
    if target <= 0
        k(i) = 0; continue;
    end
    val = 0;
    for n = 0:5000
        val = nbincdf(n, r, p);
        if val >= target - 1e-12
            k(i) = n;
            break;
        end
    end
end
end

function y = ppval(pp, x)
% PPVAL  Evaluate a piecewise polynomial structure at points x.
br = pp.breaks;
cf = pp.coefs;
y = zeros(size(x));
for k = 1:numel(x)
    v = x(k);
    i = find(br <= v, 1, 'last');
    if isempty(i)
        i = 1;
    end
    i = max(1, min(numel(br) - 1, i));
    t = v - br(i);
    y(k) = polyval(cf(i, :), t);
end
end

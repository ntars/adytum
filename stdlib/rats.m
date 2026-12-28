function s = rats(x)
% RATS  Rational string representation (via rat).
[n, d] = rat(x);
if numel(x) == 1
    if d == 1
        s = sprintf('%d', n);
    else
        s = sprintf('%d/%d', n, d);
    end
    return;
end
s = cell(size(x));
for i = 1:numel(x)
    if d(i) == 1
        s{i} = sprintf('%d', n(i));
    else
        s{i} = sprintf('%d/%d', n(i), d(i));
    end
end
end

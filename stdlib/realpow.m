function y = realpow(x, b)
% REALPOW  Elementwise power restricted to real results.
y = zeros(size(x));
for i = 1:numel(x)
    xx = x(i);
    bb = b(min(i, numel(b)));
    if xx < 0 && bb ~= fix(bb)
        y(i) = NaN;
    else
        y(i) = xx^bb;
    end
end
end

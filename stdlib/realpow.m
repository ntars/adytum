function y = realpow(x, b)
% REALPOW  Elementwise power restricted to real results.
y = zeros(size(x));
for i = 1:numel(x)
    xx = x(i);
    bb = b(min(i, numel(b)));
    if xx < 0 && bb ~= fix(bb)
        error('Adytum:InvalidArgument', 'realpow: X and Y must be real');
    end
    y(i) = xx^bb;
end
end

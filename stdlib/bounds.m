function b = bounds(x)
% BOUNDS  [minimum, maximum] of the elements of x.
if isempty(x)
    b = [NaN, NaN];
    return;
end
b = [min(x(:)), max(x(:))];
end

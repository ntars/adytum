function y = dot(a, b)
% DOT  Inner product of two vectors.
y = sum(a(:) .* b(:));
end

function tf = ismembertol(a, b, tol)
% ISMEMBERTOOL  True where an element of a is within tol of some element of b.
if nargin < 3
    tol = 1e-12;
end
tf = false(size(a));
for i = 1:numel(a)
    tf(i) = any(abs(b(:) - a(i)) <= tol);
end
end

function tf = iscomplex(x)
% ISCOMPLEX  True when x has a nonzero imaginary component.
tf = ~isreal(x);
end

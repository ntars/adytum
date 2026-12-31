function p = pole(sys)
% POLE  Poles of a tf/ss/zpk system descriptor.
if isstruct(sys) && isfield(sys, 'Type')
    tp = sys.Type;
else
    error('Adytum:InvalidArgument', 'pole: expected a system descriptor');
end
if strcmp(tp, 'tf')
    p = roots(sys.Den);
elseif strcmp(tp, 'zpk')
    p = sys.P(:);
elseif strcmp(tp, 'ss')
    p = eig(sys.A);
else
    error('Adytum:InvalidArgument', 'pole: unknown system type');
end
end

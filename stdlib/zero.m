function z = zero(sys)
% ZERO  Zeros of a tf/ss/zpk system descriptor.
if isstruct(sys) && isfield(sys, 'Type')
    tp = sys.Type;
else
    error('Adytum:InvalidArgument', 'zero: expected a system descriptor');
end
if strcmp(tp, 'tf')
    n = sys.Num;
    while numel(n) > 1 && n(1) == 0
        n = n(2:end);
    end
    if numel(n) <= 1
        z = [];
    else
        z = roots(n);
    end
elseif strcmp(tp, 'zpk')
    z = sys.Z(:);
elseif strcmp(tp, 'ss')
    num = ss2tf(sys.A, sys.B, sys.C, sys.D, 1);
    if numel(num) <= 1 || all(num == 0)
        z = [];
    else
        z = roots(num);
    end
else
    error('Adytum:InvalidArgument', 'zero: unknown system type');
end
end

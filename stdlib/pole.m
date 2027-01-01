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
elseif strcmp(tp, 'pid')
    if sys.Ki == 0
        if isfield(sys, 'Tf') && sys.Tf > 0
            p = -1 / sys.Tf;
        else
            p = zeros(0, 1);
        end
    else
        if isfield(sys, 'Tf') && sys.Tf > 0
            p = [0; -1 / sys.Tf];
        else
            p = 0;
        end
    end
else
    error('Adytum:InvalidArgument', 'pole: unknown system type');
end
end

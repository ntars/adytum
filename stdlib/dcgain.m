function g = dcgain(sys)
% DCGAIN  DC gain H(0) of a tf/ss/zpk descriptor.
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'dcgain: expected a system descriptor');
end
if strcmp(sys.Type, 'tf')
    g = polyval(sys.Num, 0) / polyval(sys.Den, 0);
elseif strcmp(sys.Type, 'ss')
    if isempty(sys.A)
        g = sys.D(1, 1);
    elseif rcond(sys.A) == 0
        g = Inf;
    else
        g = sys.C(1, :) * (-sys.A \ sys.B(:, 1)) + sys.D(1, 1);
    end
elseif strcmp(sys.Type, 'pid')
    if sys.Ki > 0
        g = Inf;
    else
        g = sys.Kp;
    end
elseif strcmp(sys.Type, 'zpk')
    num = prod(-sys.Z);
    den = prod(-sys.P);
    if isempty(sys.Z), num = 1; end
    if isempty(sys.P), den = 1; end
    g = sys.K * num / den;
else
    error('Adytum:InvalidArgument', 'dcgain: unknown system type');
end
end

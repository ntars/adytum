function [y, t] = initial(sys, x0, t)
% INITIAL  Free response of a state-space/tf system from initial state x0.
if isstruct(sys) && isfield(sys, 'Type')
    if strcmp(sys.Type, 'ss')
        A = sys.A; C = sys.C;
    elseif strcmp(sys.Type, 'tf')
        [A, B, C, D] = tf2ss(sys.Num, sys.Den);
    elseif strcmp(sys.Type, 'zpk')
        [n, d] = zp2tf(sys.Z, sys.P, sys.K);
        [A, B, C, D] = tf2ss(n, d);
    else
        error('Adytum:InvalidArgument', 'initial: unknown system type');
    end
else
    error('Adytum:InvalidArgument', 'initial: expected a system descriptor');
end
n = size(A, 1);
if nargin < 3 || isempty(t)
    t = linspace(0, 10, 101)';
end
t = t(:);
x0 = x0(:);
y = zeros(numel(t), 1);
for k = 1:numel(t)
    y(k) = C(1, :) * (expm(A * t(k)) * x0);
end
if nargout == 0
    plot(t, y);
end
end

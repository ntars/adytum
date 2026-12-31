function sys = feedback(sys1, sys2, sign)
% FEEDBACK  Close feedback loop for tf descriptors (default negative).
if nargin < 3, sign = -1; end
if ~(isstruct(sys1) && strcmp(sys1.Type, 'tf') && isstruct(sys2) && strcmp(sys2.Type, 'tf'))
    error('Adytum:InvalidArgument', 'feedback: expected tf descriptors');
end
n1 = sys1.Num; d1 = sys1.Den;
n2 = sys2.Num; d2 = sys2.Den;
num = conv(n1, d2);
den = polyadd(conv(d1, d2), -sign * conv(n1, n2));
sys = tf(num, den);
end

function c = polyadd(a, b)
na = numel(a); nb = numel(b); n = max(na, nb);
a = [zeros(1, n - na), a(:).'];
b = [zeros(1, n - nb), b(:).'];
c = a + b;
end

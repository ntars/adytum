function sys = parallel(sys1, sys2)
% PARALLEL  Parallel connection (sum) of two tf systems.
if strcmp(sys1.Type, 'tf') && strcmp(sys2.Type, 'tf')
    d1 = sys1.Den; d2 = sys2.Den;
    n1 = sys1.Num; n2 = sys2.Num;
    d = conv(d1, d2);
    a = polyadd(conv(n1, d2), conv(n2, d1));
    sys = tf(a, d);
else
    error('Adytum:Unsupported', 'parallel: only tf descriptors supported');
end
end

function c = polyadd(a, b)
na = numel(a); nb = numel(b); n = max(na, nb);
a = [zeros(1, n - na), a(:).'];
b = [zeros(1, n - nb), b(:).'];
c = a + b;
end

function sys = series(sys1, sys2)
% SERIES  Series (cascade) connection of two tf systems.
if strcmp(sys1.Type, 'tf') && strcmp(sys2.Type, 'tf')
    sys = tf(conv(sys1.Num, sys2.Num), conv(sys1.Den, sys2.Den));
else
    error('Adytum:Unsupported', 'series: only tf descriptors supported');
end
end

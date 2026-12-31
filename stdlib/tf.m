function sys = tf(num, den)
% TF  Transfer function descriptor struct (Num/Den).
if nargin == 1
    sys = num;
    return;
end
sys = struct('Type', 'tf', 'Num', num, 'Den', den);
end

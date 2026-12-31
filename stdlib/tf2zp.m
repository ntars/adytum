function [z, p, k] = tf2zp(num, den)
% TF2ZP  Convert transfer function numerator/denominator to zeros, poles, gain.
num = trim_lead(num(:).');
den = trim_lead(den(:).');
z = roots(num);
p = roots(den);
k = num(1) / den(1);
end

function v = trim_lead(v)
i = 1;
while i < numel(v) && v(i) == 0
    i = i + 1;
end
v = v(i:end);
end

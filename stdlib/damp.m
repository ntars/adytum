function [wn, zeta, p] = damp(sys)
% DAMP  Natural frequencies and damping ratios of system poles.
p = pole(sys);
wn = abs(p);
zeta = zeros(size(p));
for i = 1:numel(p)
    if wn(i) == 0
        zeta(i) = -real(p(i));
    else
        zeta(i) = -real(p(i)) / wn(i);
    end
end
end

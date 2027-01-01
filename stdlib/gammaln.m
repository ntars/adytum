function y = gammaln(x)
% GAMMALN  log(gamma(x)) elementwise via the Lanczos approximation.
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if isnan(z)
        y(k) = NaN;
    elseif isinf(z) && z > 0
        y(k) = Inf;
    elseif z < 0 && z == fix(z)
        y(k) = Inf;
    elseif z < 0
        y(k) = log(pi / abs(sin(pi * z))) - gammaln_pos(1 - z);
    elseif z == 0
        y(k) = Inf;
    else
        y(k) = gammaln_pos(z);
    end
end
end

function v = gammaln_pos(z)
if z < 1
    v = gammaln_pos(z + 1) - log(z);
    return;
end
c = [0.99999999999980993, 676.5203681218851, -1259.1392167224028, ...
     771.32342877765313, -176.61502916214059, 12.507343278686905, ...
     -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7];
z = z - 1;
a = c(1);
for i = 1:8
    a = a + c(i + 1) / (z + i);
end
t = z + 7.5;
v = 0.5 * log(2 * pi) + (z + 0.5) * log(t) - t + log(a);
end

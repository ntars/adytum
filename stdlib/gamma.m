function y = gamma(x)
% GAMMA  Gamma function (Lanczos approximation, reflection for x < 0.5).
g = 7;
c = [0.99999999999980993, 676.5203681218851, -1259.1392167224028, ...
     771.32342877765313, -176.61502916214059, 12.507343278686905, ...
     -0.13857109526572012, 9.9843695780195716e-6, 1.5056327351493116e-7];
y = zeros(size(x));
for k = 1:numel(x)
    v = x(k);
    if isnan(v)
        y(k) = NaN;
    elseif isinf(v)
        if v > 0
            y(k) = Inf;
        else
            y(k) = NaN;
        end
    elseif v <= 0 && v == floor(v)
        y(k) = Inf;
    elseif v < 0.5
        y(k) = pi / (sin(pi * v) * gamma(1 - v));
    else
        z = v - 1;
        acc = c(1);
        for i = 1:8
            acc = acc + c(i + 1) / (z + i);
        end
        t = z + g + 0.5;
        y(k) = sqrt(2 * pi) * t^(z + 0.5) * exp(-t) * acc;
    end
end
end

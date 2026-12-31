function y = erfcx(x)
% ERFCX  Scaled complementary error function exp(x^2)*erfc(x).
y = zeros(size(x));
for k = 1:numel(x)
    t = x(k);
    if t > 26
        y(k) = (1 - 0.5 ./ t^2 + 0.75 ./ t^4 - 1.875 ./ t^6) / (sqrt(pi) * t);
    elseif t < -26
        y(k) = 2 * exp(t^2);
    else
        y(k) = exp(t^2) * erfc(t);
    end
end
end

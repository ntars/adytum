function y = expint(x)
% EXPINT  Exponential integral E1(x) for positive x.
y = zeros(size(x));
for k = 1:numel(x)
    z = x(k);
    if z < 0
        y(k) = NaN;
    elseif z == 0
        y(k) = Inf;
    elseif z <= 1
        s = -0.5772156649015329 - log(z);
        term = 1;
        for n = 1:100
            term = -term * z / n;
            s = s - term / n;
            if abs(term / n) < 1e-16
                break;
            end
        end
        y(k) = s;
    else
        s = 0; term = 1; fact = 1;
        for n = 1:40
            fact = fact * n;
            term = term / (-z);
            s = s + fact * term;
            if abs(fact * term) < 1e-16 * abs(s) && n > 2
                break;
            end
        end
        y(k) = exp(-z) / z * (1 + s);
    end
end
end

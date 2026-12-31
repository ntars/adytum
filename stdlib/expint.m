function y = expint(x)
% EXPINT  Exponential integral E1(x) for positive real x.
y = NaN(size(x));
for k = 1:numel(x)
    z = x(k);
    if z < 0
        y(k) = NaN;
    elseif z == 0
        y(k) = Inf;
    elseif z <= 1
        s = -0.5772156649015329 - log(z);
        term = 1;
        for n = 1:200
            term = -term * z / n;
            s = s - term / n;
            if abs(term / n) < 1e-17 * max(1, abs(s))
                break;
            end
        end
        y(k) = s;
    else
        % Continued fraction: E1(z) = exp(-z) * 1/(z+1 - 1/(z+3 - 4/(z+5 - ...)))
        val = 0;
        for n = 200:-1:1
            den = z + 2 * n - 1;
            if n == 1
                num = 1;
            else
                num = (n - 1) * (n - 1);
            end
            val = num / (den - val);
        end
        y(k) = val * exp(-z);
    end
end
end

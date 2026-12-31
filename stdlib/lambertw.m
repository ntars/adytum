function y = lambertw(k, x)
% LAMBERTW  Lambert W function for branches k=0 and k=-1 (real inputs).
if nargin == 1
    x = k;
    k = 0;
end
y = zeros(size(x));
for i = 1:numel(x)
    xx = x(i);
    if xx == 0
        y(i) = 0; continue;
    end
    if k == 0
        if abs(xx + exp(-1)) < 1e-14
            y(i) = -1; continue;
        end
        if xx < -exp(-1)
            y(i) = NaN; continue;
        end
        if xx <= 3
            w = xx / (1 + xx);
        else
            w = log(xx) - log(log(xx));
        end
    elseif k == -1
        if xx >= 0 || xx < -exp(-1)
            y(i) = NaN; continue;
        end
        if abs(xx + exp(-1)) < 1e-14
            y(i) = -1; continue;
        end
        if xx < -0.3
            w = -2;
        else
            w = log(-xx) - 1;
        end
    else
        error('Adytum:Unsupported', 'lambertw: only branches 0 and -1 supported');
    end
    for it = 1:100
        ew = exp(w);
        f = w * ew - xx;
        fp = ew * (w + 1);
        dw = f / fp;
        w = w - dw;
        if abs(dw) < 1e-14 * max(1, abs(w))
            break;
        end
    end
    y(i) = w;
end
end

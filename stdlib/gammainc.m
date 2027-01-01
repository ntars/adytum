function p = gammainc(x, a, type)
% GAMMAINC  Regularized incomplete gamma P(a, x) or Q(a, x) for 'upper'.
if nargin < 3 || isempty(type), type = 'lower'; end
p = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if isinf(xv) && xv > 0
        p(k) = 1;
    elseif xv <= 0
        p(k) = 0;
    elseif xv < a + 1
        ap = a;
        s = 1 / a;
        del = s;
        for n = 1:200
            ap = ap + 1;
            del = del * xv / ap;
            s = s + del;
            if abs(del) < abs(s) * 1e-14
                break;
            end
        end
        p(k) = s * exp(-xv + a * log(xv) - gammaln(a));
    else
        b = xv + 1 - a;
        c = 1 / 1e-300;
        d = 1 / b;
        h = d;
        for i = 1:200
            an = -i * (i - a);
            b = b + 2;
            d = an * d + b;
            if abs(d) < 1e-300
                d = 1e-300;
            end
            c = b + an / c;
            if abs(c) < 1e-300
                c = 1e-300;
            end
            d = 1 / d;
            del = d * c;
            h = h * del;
            if abs(del - 1) < 1e-14
                break;
            end
        end
        q = exp(-xv + a * log(xv) - gammaln(a)) * h;
        p(k) = 1 - q;
    end
end
if strcmpi(char(type), 'upper')
    p = 1 - p;
end
end

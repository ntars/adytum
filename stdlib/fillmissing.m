function y = fillmissing(x)
% FILLMISSING  Fill NaN entries by linear interpolation (nearest at ends).
x = x(:);
n = numel(x);
y = x;
for k = 1:n
    if isnan(x(k))
        prev = 0;
        for i = k - 1:-1:1
            if ~isnan(x(i))
                prev = i;
                break;
            end
        end
        next = 0;
        for i = k + 1:n
            if ~isnan(x(i))
                next = i;
                break;
            end
        end
        if prev == 0 && next == 0
            y(k) = NaN;
        elseif prev == 0
            y(k) = x(next);
        elseif next == 0
            y(k) = x(prev);
        else
            t = (k - prev) / (next - prev);
            y(k) = x(prev) + t * (x(next) - x(prev));
        end
    end
end
end

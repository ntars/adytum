function y = fwht(x, order)
% FWHT  Fast Walsh-Hadamard transform (natural order, unnormalized).
x = x(:);
n = numel(x);
h = 1;
while h < n
    for i = 1:2*h:n
        for j = i:i+h-1
            a = x(j);
            b = x(j + h);
            x(j) = a + b;
            x(j + h) = a - b;
        end
    end
    h = 2 * h;
end
if nargin > 1 && strcmpi(order, 'normalized')
    y = x / sqrt(n);
else
    y = x;
end
end

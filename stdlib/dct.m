function y = dct(x)
% DCT  Orthonormal type-II discrete cosine transform (vectors).
x = x(:);
N = numel(x);
y = zeros(N, 1);
for k = 0:N-1
    s = 0;
    for n = 0:N-1
        s = s + x(n + 1) * cos(pi * (n + 0.5) * k / N);
    end
    if k == 0
        w = sqrt(1 / N);
    else
        w = sqrt(2 / N);
    end
    y(k + 1) = w * s;
end
end

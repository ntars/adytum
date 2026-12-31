function x = idct(y)
% IDCT  Inverse orthonormal type-II discrete cosine transform.
y = y(:);
N = numel(y);
x = zeros(N, 1);
for n = 0:N-1
    s = y(1) * sqrt(1 / N);
    for k = 1:N-1
        s = s + sqrt(2 / N) * y(k + 1) * cos(pi * (n + 0.5) * k / N);
    end
    x(n + 1) = s;
end
end

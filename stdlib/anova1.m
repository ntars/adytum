function p = anova1(X)
% ANOVA1  One-way ANOVA p-value (columns of X are groups).
[m, k] = size(X);
N = m * k;
grand = mean(X(:));
ssb = 0;
ssw = 0;
for j = 1:k
    g = mean(X(:, j));
    ssb = ssb + m * (g - grand)^2;
    for i = 1:m
        ssw = ssw + (X(i, j) - g)^2;
    end
end
dfb = k - 1;
dfw = N - k;
F = (ssb / dfb) / (ssw / dfw);
p = 1 - fcdf(F, dfb, dfw);
end

function p = anova2(X)
% ANOVA2  Two-way ANOVA without replication: p-values for rows and columns.
[r, c] = size(X);
grand = mean(X(:));
rowm = mean(X, 2);
colm = mean(X, 1);
ssr = c * sum((rowm - grand) .^ 2);
ssc = r * sum((colm - grand) .^ 2);
sst = sum(sum((X - grand) .^ 2));
sse = sst - ssr - ssc;
dfr = r - 1;
dfc = c - 1;
dfe = (r - 1) * (c - 1);
fr = (ssr / dfr) / (sse / dfe);
fc = (ssc / dfc) / (sse / dfe);
p = [1 - fcdf(fr, dfr, dfe), 1 - fcdf(fc, dfc, dfe)];
end

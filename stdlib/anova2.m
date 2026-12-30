function [p, tbl, stats] = anova2(X, reps)
% ANOVA2  Two-way ANOVA without replication: p = [p_rows, p_cols].
%   [p, tbl, stats] = anova2(X, reps); reps must be 1 (no replication).
if nargin < 2 || isempty(reps)
  reps = 1;
end
if reps ~= 1
  error('Adytum:Unsupported', 'anova2: replication (reps > 1) is not supported');
end
[r, c] = size(X);
grand = mean(X(:));
rowm = mean(X, 2);
colm = mean(X, 1);
ssr = c * sum((rowm - grand) .^ 2);
ssc = r * sum((colm - grand) .^ 2);
sst = sum(sum((X - grand) .^ 2));
sse = sst - ssr - ssc;
if sse < 0 && sse > -1e-10
  sse = 0;
end
dfr = r - 1;
dfc = c - 1;
dfe = (r - 1) * (c - 1);
if dfe <= 0
  error('Adytum:anova2:NoResidual', 'anova2: no residual degrees of freedom');
end
msr = ssr / dfr;
msc = ssc / dfc;
mse = sse / dfe;
fr = msr / mse;
fc = msc / mse;
pr = betainc(dfe / (dfe + dfr * fr), dfe / 2, dfr / 2);
pc = betainc(dfe / (dfe + dfc * fc), dfe / 2, dfc / 2);
p = [pr, pc];
tbl = {'Source', 'SS', 'df', 'MS', 'F', 'Prob';
  'Columns', ssc, dfc, msc, fc, pc;
  'Rows', ssr, dfr, msr, fr, pr;
  'Error', sse, dfe, mse, [], [];
  'Total', sst, dfr + dfc + dfe, [], [], []};
stats = struct();
stats.rowmeans = rowm(:);
stats.colmeans = colm(:);
stats.df = [dfr, dfc, dfe];
stats.s = sqrt(mse);
end

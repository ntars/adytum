function [p, tbl, stats] = anova1(y, group)
% ANOVA1  One-way ANOVA.
%   p = anova1(y) treats the columns of a matrix as groups (a vector is one
%   group); p = anova1(y, group) groups the vector y by group (numeric or
%   cell array of names).
%   [p, tbl, stats] = anova1(...) returns the ANOVA table cell and a stats
%   struct (gnames, n, means, df, s).
if nargin < 2 || isempty(group)
  if size(y, 1) == 1 || size(y, 2) == 1
    yy = y(:);
    g = ones(numel(yy), 1);
    k = 1;
    gnames = {'1'};
  else
    k = size(y, 2);
    yy = [];
    g = [];
    for j = 1:k
      col = y(:, j);
      yy = [yy; col(:)];
      g = [g; j * ones(numel(col), 1)];
    end
    gnames = cell(1, k);
    for j = 1:k
      gnames{j} = sprintf('%d', j);
    end
  end
else
  yy = y(:);
  if numel(group) ~= numel(yy)
    error('Adytum:InvalidArgument', 'anova1: y and group must have the same length');
  end
  if iscell(group)
    g = zeros(numel(group), 1);
    gnames = {};
    for i = 1:numel(group)
      name = group{i};
      idx = 0;
      for j = 1:numel(gnames)
        if strcmp(gnames{j}, name)
          idx = j;
          break;
        end
      end
      if idx == 0
        gnames{end + 1} = name;
        idx = numel(gnames);
      end
      g(i) = idx;
    end
  else
    g = group(:);
    u = unique(g);
    gnames = cell(1, numel(u));
    for j = 1:numel(u)
      gnames{j} = sprintf('%g', u(j));
    end
    for i = 1:numel(g)
      for j = 1:numel(u)
        if g(i) == u(j)
          g(i) = j;
          break;
        end
      end
    end
  end
  k = numel(gnames);
end
N = numel(yy);
grand = mean(yy);
ssb = 0;
ssw = 0;
means = zeros(k, 1);
ns = zeros(k, 1);
for j = 1:k
  vals = yy(g == j);
  ns(j) = numel(vals);
  means(j) = mean(vals);
  ssb = ssb + ns(j) * (means(j) - grand)^2;
  ssw = ssw + sum((vals - means(j)).^2);
end
dfb = k - 1;
dfw = N - k;
if dfw <= 0
  error('Adytum:anova1:NoResidual', 'anova1: no residual degrees of freedom');
end
if dfb == 0
  msb = 0;
  F = 0;
  p = 1;
else
  msb = ssb / dfb;
  msw = ssw / dfw;
  F = msb / msw;
  p = betainc(dfw / (dfw + dfb * F), dfw / 2, dfb / 2);
end
msw = ssw / dfw;
tbl = {'Source', 'SS', 'df', 'MS', 'F', 'Prob';
  'Groups', ssb, dfb, msb, F, p;
  'Error', ssw, dfw, msw, [], [];
  'Total', ssb + ssw, dfb + dfw, [], [], []};
stats = struct();
stats.gnames = gnames;
stats.n = ns;
stats.means = means;
stats.df = dfw;
stats.s = sqrt(msw);
end

function p = friedman(X, reps, displayopt)
% FRIEDMAN  Friedman test for nonparametric two-way analysis of variance.
%   P = friedman(X) tests the null hypothesis that column treatments in X
%   have the same distribution against blocks (rows). P = friedman(X, REPS)
%   treats each group of REPS consecutive rows as one block and ranks the
%   within-block treatment means. Missing values are not supported. Ties
%   are assigned average ranks and the Friedman statistic includes the
%   standard tie correction. The p-value is the upper tail of the
%   chi-square distribution with K-1 degrees of freedom.
if nargin < 1
    error('Adytum:InvalidArgument', 'friedman: X is required');
end
if ~isnumeric(X) || isempty(X) || ndims(X) ~= 2
    error('Adytum:InvalidArgument', 'friedman: X must be a nonempty numeric matrix');
end
if any(~isfinite(double(X(:))))
    error('Adytum:InvalidArgument', 'friedman: X must contain only finite values');
end
if nargin < 2 || isempty(reps)
    reps = 1;
end
if ~isnumeric(reps) || numel(reps) ~= 1 || ~isfinite(double(reps)) || double(reps) < 1 || floor(double(reps)) ~= double(reps)
    error('Adytum:InvalidArgument', 'friedman: reps must be a positive integer');
end
reps = double(reps);
if nargin >= 3 && ~isempty(displayopt)
    if ~(ischar(displayopt) || (isnumeric(displayopt) && numel(displayopt) == 1))
        error('Adytum:InvalidArgument', 'friedman: displayopt must be ''on'' or ''off''');
    end
end
[m, k] = size(X);
if k < 2
    error('Adytum:InvalidArgument', 'friedman: X must have at least two columns');
end
if mod(m, reps) ~= 0
    error('Adytum:InvalidArgument', 'friedman: rows of X must be divisible by reps');
end
n = m / reps;
Xm = zeros(n, k);
if reps == 1
    Xm = double(X);
else
    for i = 1:n
        rows = (i - 1) * reps + 1:i * reps;
        Xm(i, :) = mean(double(X(rows, :)), 1);
    end
end
R = zeros(1, k);
tie_total = 0;
for i = 1:n
    row = Xm(i, :);
    ranks = rank_row(row);
    R = R + ranks;
    tie_total = tie_total + tie_sum(row);
end
Q = 12 / (n * k * (k + 1)) * sum(R .^ 2) - 3 * n * (k + 1);
denom = n * (k ^ 3 - k);
if denom > 0
    T = tie_total / denom;
else
    T = 0;
end
if T >= 1 - 1e-15
    Qc = 0;
else
    Qc = Q / (1 - T);
end
if Qc < 0
    Qc = 0;
end
p = 1 - chi2cdf(Qc, k - 1);
end

function r = rank_row(v)
n = numel(v);
r = zeros(1, n);
for i = 1:n
    less = sum(v < v(i));
    eq = sum(v == v(i));
    r(i) = less + (eq + 1) / 2;
end
end

function total = tie_sum(v)
s = sort(v);
n = numel(s);
total = 0;
i = 1;
while i <= n
    j = i;
    while j < n && s(j + 1) == s(i)
        j = j + 1;
    end
    t = j - i + 1;
    total = total + t ^ 3 - t;
    i = j + 1;
end
end

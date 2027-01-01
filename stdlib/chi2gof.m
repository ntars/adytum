function [h, p, st] = chi2gof(x, varargin)
% CHI2GOF  Chi-square goodness-of-fit test.
%   H = CHI2GOF(X) tests whether the sample vector X is consistent with a
%   normal distribution whose mean and standard deviation are estimated
%   from X (10 equal-width bins, 2 estimated parameters). [H, P, ST] =
%   CHI2GOF(X, Name, Value) also returns the p-value and a stats struct
%   with fields chi2stat, df, edges, O and E. Name-value options:
%   'Edges' (strictly increasing bin edges, last may be Inf), 'NBins'
%   (default 10, or numel(Expected) when only Expected is given),
%   'CDF' (function handle, distribution name fitted by FITDIST, or
%   distribution descriptor from MAKEDIST), 'Expected' (explicit positive
%   expected counts), and 'NParams' (nonnegative number of estimated
%   parameters; defaults to 0 for function handles/descriptors/Expected
%   and to the fitted parameter count for distribution names). Bins are
%   (edge_i, edge_(i+1)] with the leftmost edge included in bin 1;
%   observations outside [edges(1), edges(end)] are ignored. Probabilities
%   obtained from a CDF are normalized across the bins. H is true when
%   P < 0.05.
if nargin < 1
  error('Adytum:InvalidArgument', 'chi2gof: X is required');
end
if ~isnumeric(x) || isempty(x) || ~isvector(x)
  error('Adytum:InvalidArgument', 'chi2gof: X must be a nonempty numeric vector');
end
x = double(x(:));
if any(~isfinite(x))
  error('Adytum:InvalidArgument', 'chi2gof: X must contain only finite values');
end
edges_given = false;
edges = [];
nbins_given = false;
nbins = 10;
cdf_given = false;
cdf_spec = [];
expected_given = false;
expected = [];
nparams_given = false;
nparams = 0;
k = 1;
while k <= numel(varargin)
  if ~(ischar(varargin{k}) || isstring(varargin{k}))
    error('Adytum:InvalidArgument', 'chi2gof: options must be name-value pairs');
  end
  if k + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'chi2gof: option value missing');
  end
  nm = lower(char(varargin{k}));
  val = varargin{k + 1};
  if strcmp(nm, 'edges')
    if ~isnumeric(val) || isempty(val) || ndims(val) > 2 || ~isvector(val)
      error('Adytum:InvalidArgument', 'chi2gof: Edges must be a numeric vector');
    end
    edges = double(val(:).');
    edges_given = true;
  elseif strcmp(nm, 'nbins')
    if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || val < 2 || val ~= floor(val)
      error('Adytum:InvalidArgument', 'chi2gof: NBins must be an integer >= 2');
    end
    nbins = double(val);
    nbins_given = true;
  elseif strcmp(nm, 'cdf')
    cdf_spec = val;
    cdf_given = true;
  elseif strcmp(nm, 'expected')
    if ~isnumeric(val) || isempty(val) || ndims(val) > 2 || ~isvector(val)
      error('Adytum:InvalidArgument', 'chi2gof: Expected must be a numeric vector');
    end
    expected = double(val(:));
    expected_given = true;
  elseif strcmp(nm, 'nparams')
    if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || val < 0 || val ~= floor(val)
      error('Adytum:InvalidArgument', 'chi2gof: NParams must be a nonnegative integer');
    end
    nparams = double(val);
    nparams_given = true;
  else
    error('Adytum:InvalidArgument', 'chi2gof: unknown option');
  end
  k = k + 2;
end
if edges_given
  if any(isnan(edges)) || numel(edges) < 2
    error('Adytum:InvalidArgument', 'chi2gof: Edges must contain at least two non-NaN values');
  end
  if any(diff(edges) <= 0)
    error('Adytum:InvalidArgument', 'chi2gof: Edges must be strictly increasing');
  end
  if any(~isfinite(edges(2:end - 1)))
    error('Adytum:InvalidArgument', 'chi2gof: only the first and last edges may be infinite');
  end
else
  if expected_given && ~nbins_given
    nbins = numel(expected);
  end
  xmin = min(x);
  xmax = max(x);
  if xmin == xmax
    error('Adytum:InvalidArgument', 'chi2gof: cannot build bins from constant data; supply Edges');
  end
  edges = linspace(xmin, xmax, nbins + 1);
end
B = numel(edges) - 1;
if expected_given && numel(expected) ~= B
  error('Adytum:InvalidArgument', 'chi2gof: Expected length must equal the number of bins');
end
O = zeros(B, 1);
for i = 1:numel(x)
  v = x(i);
  if v < edges(1) || v > edges(B + 1)
    continue;
  end
  b = 0;
  if v == edges(1)
    b = 1;
  else
    for j = 1:B
      if v <= edges(j + 1)
        b = j;
        break;
      end
    end
  end
  if b >= 1
    O(b) = O(b) + 1;
  end
end
N = sum(O);
if N == 0
  error('Adytum:InvalidArgument', 'chi2gof: no observations fall inside the bin edges');
end
if expected_given
  E = expected;
  if any(~isfinite(E)) || any(E <= 0)
    error('Adytum:InvalidArgument', 'chi2gof: Expected counts must be finite and positive');
  end
  npar = nparams_given * nparams;
  if ~nparams_given
    npar = 0;
  end
else
  if ~cdf_given
    cdf_spec = 'normal';
  end
  if strcmp(class(cdf_spec), 'function_handle')
    npar = 0;
    if nparams_given
      npar = nparams;
    end
    F = zeros(1, B + 1);
    for j = 1:B + 1
      F(j) = eval_handle_cdf(cdf_spec, edges(j));
    end
    pv = diff(F);
  elseif ischar(cdf_spec) || isstring(cdf_spec)
    d = fitdist(x, char(cdf_spec));
    npar = nparams_from_type(d.Type);
    if nparams_given
      npar = nparams;
    end
    F = zeros(1, B + 1);
    for j = 1:B + 1
      F(j) = eval_dist_cdf(d, edges(j));
    end
    pv = diff(F);
  elseif isstruct(cdf_spec) && isfield(cdf_spec, 'Type')
    npar = 0;
    if nparams_given
      npar = nparams;
    end
    F = zeros(1, B + 1);
    for j = 1:B + 1
      F(j) = eval_dist_cdf(cdf_spec, edges(j));
    end
    pv = diff(F);
  else
    error('Adytum:InvalidArgument', 'chi2gof: CDF must be a function handle, distribution name or descriptor');
  end
  pv = pv(:);
  pv(pv < 0) = 0;
  tot = sum(pv);
  if tot <= 0
    error('Adytum:InvalidArgument', 'chi2gof: CDF assigns zero probability to all bins');
  end
  pv = pv / tot;
  E = N * pv;
  if any(E <= 0)
    error('Adytum:InvalidArgument', 'chi2gof: expected counts must be positive');
  end
end
df = B - 1 - npar;
if df <= 0
  error('Adytum:InvalidArgument', 'chi2gof: degrees of freedom must be positive');
end
chi2stat = sum((O - E) .^ 2 ./ E);
pval = 1 - chi2cdf(chi2stat, df);
if pval < 0
  pval = 0;
elseif pval > 1
  pval = 1;
end
p = pval;
h = logical(p < 0.05);
st = struct('chi2stat', chi2stat, 'df', df, 'edges', edges, 'O', O, 'E', E);
end

function v = eval_handle_cdf(fh, e)
if e == -Inf
  v = 0;
  return;
end
if e == Inf
  v = 1;
  return;
end
r = fh(e);
if ~isnumeric(r) || numel(r) ~= 1
  error('Adytum:InvalidArgument', 'chi2gof: CDF handle must return a numeric scalar');
end
v = double(r);
end

function v = eval_dist_cdf(d, e)
if e == -Inf
  v = 0;
  return;
end
if e == Inf
  v = 1;
  return;
end
v = double(cdf(d, e));
end

function np = nparams_from_type(tp)
t = char(tp);
if strcmp(t, 'Normal') || strcmp(t, 'Gamma') || strcmp(t, 'Beta') || strcmp(t, 'Lognormal') || strcmp(t, 'Uniform') || strcmp(t, 'Weibull')
  np = 2;
elseif strcmp(t, 'Exponential') || strcmp(t, 'Rayleigh') || strcmp(t, 'Poisson')
  np = 1;
elseif strcmp(t, 'Binomial')
  np = 2;
else
  error('Adytum:InvalidArgument', 'chi2gof: unsupported distribution name');
end
end

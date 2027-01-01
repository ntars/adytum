function d = fitdist(x, name, varargin)
% FITDIST  Fit a probability distribution descriptor to sample data.
%   D = FITDIST(X, NAME) fits the named distribution to the vector X and
%   returns a MAKEDIST-compatible descriptor struct (usable with PDF, CDF
%   and ICDF). Supported names (case-insensitive): Normal (mean, std),
%   Exponential (mean), Gamma (gamfit moments), Beta (betafit moments),
%   Lognormal (normal fit of log X), Rayleigh (sqrt(mean(X.^2)/2)),
%   Uniform (min, max), Poisson (mean), Binomial (mean/NTrials with the
%   'NTrials' name-value option) and Weibull (maximum likelihood via
%   bisection on the shape equation). Options: 'NTrials', N for Binomial.
if nargin < 2
  error('Adytum:InvalidArgument', 'fitdist: requires sample data and a distribution name');
end
if ~isnumeric(x) || isempty(x) || ~isvector(x)
  error('Adytum:InvalidArgument', 'fitdist: X must be a nonempty numeric vector');
end
x = double(x(:));
if any(~isfinite(x))
  error('Adytum:InvalidArgument', 'fitdist: X must contain only finite values');
end
if ~(ischar(name) || isstring(name))
  error('Adytum:InvalidArgument', 'fitdist: distribution name must be text');
end
key = lower(char(name));
if strcmp(key, 'norm'), key = 'normal'; end
if strcmp(key, 'exp'), key = 'exponential'; end
if strcmp(key, 'gam'), key = 'gamma'; end
if strcmp(key, 'logn'), key = 'lognormal'; end
if strcmp(key, 'wbl'), key = 'weibull'; end
if strcmp(key, 'rayl'), key = 'rayleigh'; end
if strcmp(key, 'unif'), key = 'uniform'; end
if strcmp(key, 'poiss'), key = 'poisson'; end
if strcmp(key, 'binom') || strcmp(key, 'bino'), key = 'binomial'; end
ntrials = [];
have_ntrials = false;
k = 1;
while k <= numel(varargin)
  if ~(ischar(varargin{k}) || isstring(varargin{k}))
    error('Adytum:InvalidArgument', 'fitdist: options must be name-value pairs');
  end
  if k + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'fitdist: option value missing');
  end
  nm = lower(char(varargin{k}));
  val = varargin{k + 1};
  if strcmp(nm, 'ntrials')
    if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || val < 1 || val ~= floor(val)
      error('Adytum:InvalidArgument', 'fitdist: NTrials must be a positive integer');
    end
    ntrials = double(val);
    have_ntrials = true;
  else
    error('Adytum:InvalidArgument', 'fitdist: unknown option');
  end
  k = k + 2;
end
if have_ntrials && ~strcmp(key, 'binomial')
  error('Adytum:InvalidArgument', 'fitdist: NTrials is only valid for the Binomial distribution');
end
switch key
  case 'normal'
    mu = mean(x);
    sigma = std(x);
    if sigma <= 0
      error('Adytum:InvalidArgument', 'fitdist: normal sigma must be positive');
    end
    d = makedist('Normal', mu, sigma);
  case 'exponential'
    if any(x < 0)
      error('Adytum:InvalidArgument', 'fitdist: exponential data must be nonnegative');
    end
    mu = mean(x);
    if mu <= 0
      error('Adytum:InvalidArgument', 'fitdist: exponential mean must be positive');
    end
    d = makedist('Exponential', mu);
  case 'gamma'
    if any(x <= 0)
      error('Adytum:InvalidArgument', 'fitdist: gamma data must be positive');
    end
    [a, b] = gamfit(x);
    if a <= 0 || b <= 0
      error('Adytum:InvalidArgument', 'fitdist: gamma parameter estimate is invalid');
    end
    d = makedist('Gamma', a, b);
  case 'beta'
    if any(x <= 0) || any(x >= 1)
      error('Adytum:InvalidArgument', 'fitdist: beta data must lie strictly in (0,1)');
    end
    [a, b] = betafit(x);
    if a <= 0 || b <= 0
      error('Adytum:InvalidArgument', 'fitdist: beta parameter estimate is invalid');
    end
    d = makedist('Beta', a, b);
  case 'lognormal'
    if any(x <= 0)
      error('Adytum:InvalidArgument', 'fitdist: lognormal data must be positive');
    end
    [mu, sigma] = lognfit(x);
    if sigma <= 0
      error('Adytum:InvalidArgument', 'fitdist: lognormal sigma must be positive');
    end
    d = makedist('Lognormal', mu, sigma);
  case 'rayleigh'
    if any(x < 0) || all(x == 0)
      error('Adytum:InvalidArgument', 'fitdist: rayleigh data must be nonnegative and not all zero');
    end
    sigma = raylfit(x);
    if sigma <= 0
      error('Adytum:InvalidArgument', 'fitdist: rayleigh sigma must be positive');
    end
    d = makedist('Rayleigh', sigma);
  case 'uniform'
    [a, b] = unifit(x);
    if a >= b
      error('Adytum:InvalidArgument', 'fitdist: uniform fit requires nonconstant data');
    end
    d = makedist('Uniform', a, b);
  case 'poisson'
    if any(x < 0) || any(x ~= floor(x))
      error('Adytum:InvalidArgument', 'fitdist: poisson data must be nonnegative integers');
    end
    lambda = mean(x);
    if lambda <= 0
      error('Adytum:InvalidArgument', 'fitdist: poisson lambda must be positive');
    end
    d = makedist('Poisson', lambda);
  case 'binomial'
    if ~have_ntrials
      error('Adytum:InvalidArgument', 'fitdist: Binomial requires the NTrials option');
    end
    if any(x < 0) || any(x > ntrials) || any(x ~= floor(x))
      error('Adytum:InvalidArgument', 'fitdist: binomial data must be integers in [0, NTrials]');
    end
    p = mean(x) / ntrials;
    if p < 0 || p > 1
      error('Adytum:InvalidArgument', 'fitdist: binomial p estimate is out of range');
    end
    d = makedist('Binomial', ntrials, p);
  case 'weibull'
    if any(x <= 0)
      error('Adytum:InvalidArgument', 'fitdist: weibull data must be positive');
    end
    xmax = max(x);
    y = x / xmax;
    ly = log(y);
    meanly = mean(ly);
    if max(ly) == min(ly)
      error('Adytum:InvalidArgument', 'fitdist: weibull fit requires nonconstant data');
    end
    lo = 1e-3;
    hi = 100;
    flo = wbl_shape_f(y, ly, meanly, lo);
    fhi = wbl_shape_f(y, ly, meanly, hi);
    while flo > 0 && lo > 1e-8
      lo = lo / 10;
      flo = wbl_shape_f(y, ly, meanly, lo);
    end
    while fhi < 0 && hi < 1e4
      hi = hi * 10;
      fhi = wbl_shape_f(y, ly, meanly, hi);
    end
    if flo * fhi > 0
      error('Adytum:InvalidArgument', 'fitdist: weibull shape root not bracketed');
    end
    for it = 1:100
      mid = (lo + hi) / 2;
      fm = wbl_shape_f(y, ly, meanly, mid);
      if flo * fm <= 0
        hi = mid;
        fhi = fm;
      else
        lo = mid;
        flo = fm;
      end
    end
    b = (lo + hi) / 2;
    a = xmax * (mean(y .^ b)) ^ (1 / b);
    if a <= 0 || b <= 0
      error('Adytum:InvalidArgument', 'fitdist: weibull parameter estimate is invalid');
    end
    d = makedist('Weibull', a, b);
  otherwise
    error('Adytum:InvalidArgument', 'fitdist: unknown distribution name');
end
end

function f = wbl_shape_f(y, ly, meanly, b)
p = y .^ b;
f = sum(p .* ly) / sum(p) - 1 / b - meanly;
end

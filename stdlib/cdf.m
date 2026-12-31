function y = cdf(pd, x, varargin)
% CDF  Cumulative distribution function of a distribution descriptor.
% Y = CDF(PD,X) evaluates the CDF of the struct PD returned by MAKEDIST.
% Y = CDF('Normal',X,MU,SIGMA) builds the named distribution first. The
% shape of X is preserved.
if nargin < 2
  error('Adytum:InvalidArgument', 'cdf: requires a distribution and input values');
end
if ~isnumeric(x)
  error('Adytum:InvalidArgument', 'cdf: X must be numeric');
end
if isstruct(pd)
  if ~isempty(varargin) || ~isfield(pd, 'Type')
    error('Adytum:InvalidArgument', 'cdf: distribution struct must come from makedist');
  end
  d = pd;
elseif ischar(pd) || isstring(pd)
  d = makedist(char(pd), varargin{:});
else
  error('Adytum:InvalidArgument', 'cdf: first argument must be a distribution struct or name');
end
tp = char(d.Type);
switch tp
  case 'Normal'
    y = normcdf(x, d.mu, d.sigma);
  case 'Uniform'
    y = unifcdf(x, d.a, d.b);
  case 'Exponential'
    y = expcdf(x, d.mu);
  case 'Gamma'
    y = gamcdf(x, d.a, d.b);
  case 'Beta'
    y = betacdf(x, d.a, d.b);
  case 'Weibull'
    y = wblcdf(x, d.a, d.b);
  case 'Rayleigh'
    y = raylcdf(x, d.sigma);
  case 'ChiSquare'
    y = chi2cdf(x, d.v);
  case 'T'
    y = tcdf(x, d.v);
  case 'F'
    y = fcdf(x, d.v1, d.v2);
  case 'Lognormal'
    y = logncdf(x, d.mu, d.sigma);
  case 'Poisson'
    y = poisscdf(x, d.lambda);
  case 'Binomial'
    y = binocdf(x, d.n, d.p);
  case 'NegativeBinomial'
    y = nbincdf(x, d.r, d.p);
  case 'Geometric'
    y = geocdf(x, d.p);
  case 'DiscreteUniform'
    y = unidcdf(x, d.n);
  otherwise
    error('Adytum:InvalidArgument', 'cdf: unsupported distribution type');
end
end

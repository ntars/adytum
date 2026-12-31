function y = pdf(pd, x, varargin)
% PDF  Probability density (or mass) function of a distribution descriptor.
% Y = PDF(PD,X) evaluates the density/mass of the struct PD returned by
% MAKEDIST. Y = PDF('Normal',X,MU,SIGMA) builds the named distribution
% first. The shape of X is preserved.
if nargin < 2
  error('Adytum:InvalidArgument', 'pdf: requires a distribution and input values');
end
if ~isnumeric(x)
  error('Adytum:InvalidArgument', 'pdf: X must be numeric');
end
if isstruct(pd)
  if ~isempty(varargin) || ~isfield(pd, 'Type')
    error('Adytum:InvalidArgument', 'pdf: distribution struct must come from makedist');
  end
  d = pd;
elseif ischar(pd) || isstring(pd)
  d = makedist(char(pd), varargin{:});
else
  error('Adytum:InvalidArgument', 'pdf: first argument must be a distribution struct or name');
end
tp = char(d.Type);
switch tp
  case 'Normal'
    y = normpdf(x, d.mu, d.sigma);
  case 'Uniform'
    y = unifpdf(x, d.a, d.b);
  case 'Exponential'
    y = exppdf(x, d.mu);
  case 'Gamma'
    y = gampdf(x, d.a, d.b);
  case 'Beta'
    y = betapdf(x, d.a, d.b);
  case 'Weibull'
    y = wblpdf(x, d.a, d.b);
  case 'Rayleigh'
    y = raylpdf(x, d.sigma);
  case 'ChiSquare'
    y = chi2pdf(x, d.v);
  case 'T'
    y = tpdf(x, d.v);
  case 'F'
    y = fpdf(x, d.v1, d.v2);
  case 'Lognormal'
    y = lognpdf(x, d.mu, d.sigma);
  case 'Poisson'
    y = poisspdf(x, d.lambda);
  case 'Binomial'
    y = binopdf(x, d.n, d.p);
  case 'NegativeBinomial'
    y = nbinpdf(x, d.r, d.p);
  case 'Geometric'
    y = geopdf(x, d.p);
  case 'DiscreteUniform'
    y = unidpdf(x, d.n);
  otherwise
    error('Adytum:InvalidArgument', 'pdf: unsupported distribution type');
end
end

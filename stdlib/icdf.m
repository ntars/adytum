function x = icdf(pd, p, varargin)
% ICDF  Inverse cumulative distribution function of a distribution descriptor.
% X = ICDF(PD,P) evaluates the quantile function of the struct PD returned
% by MAKEDIST. X = ICDF('Normal',P,MU,SIGMA) builds the named distribution
% first. Probabilities outside [0,1] map to NaN; the shape of P is kept.
if nargin < 2
  error('Adytum:InvalidArgument', 'icdf: requires a distribution and probabilities');
end
if ~isnumeric(p)
  error('Adytum:InvalidArgument', 'icdf: P must be numeric');
end
if isstruct(pd)
  if ~isempty(varargin) || ~isfield(pd, 'Type')
    error('Adytum:InvalidArgument', 'icdf: distribution struct must come from makedist');
  end
  d = pd;
elseif ischar(pd) || isstring(pd)
  d = makedist(char(pd), varargin{:});
else
  error('Adytum:InvalidArgument', 'icdf: first argument must be a distribution struct or name');
end
tp = char(d.Type);
sz = size(p);
pv = double(p(:));
out = zeros(numel(pv), 1);
for k = 1:numel(pv)
  q = pv(k);
  if isnan(q) || q < 0 || q > 1
    out(k) = NaN;
  else
    out(k) = icdf_one(tp, d, q);
  end
end
x = reshape(out, sz);
end

function v = icdf_one(tp, d, q)
if strcmp(tp, 'Normal')
  v = norminv(q, d.mu, d.sigma);
elseif strcmp(tp, 'Uniform')
  v = unifinv(q, d.a, d.b);
elseif strcmp(tp, 'Exponential')
  v = expinv(q, d.mu);
elseif strcmp(tp, 'Gamma')
  v = gaminv(q, d.a, d.b);
elseif strcmp(tp, 'Beta')
  v = betainv(q, d.a, d.b);
elseif strcmp(tp, 'Weibull')
  v = wblinv(q, d.a, d.b);
elseif strcmp(tp, 'Rayleigh')
  v = raylinv(q, d.sigma);
elseif strcmp(tp, 'ChiSquare')
  v = chi2inv(q, d.v);
elseif strcmp(tp, 'T')
  v = tinv(q, d.v);
elseif strcmp(tp, 'F')
  v = finv(q, d.v1, d.v2);
elseif strcmp(tp, 'Lognormal')
  v = logninv(q, d.mu, d.sigma);
elseif strcmp(tp, 'Poisson')
  v = poissinv(q, d.lambda);
elseif strcmp(tp, 'Binomial')
  v = binoinv(q, d.n, d.p);
elseif strcmp(tp, 'NegativeBinomial')
  v = nbininv(q, d.r, d.p);
elseif strcmp(tp, 'Geometric')
  v = geoinv(q, d.p);
elseif strcmp(tp, 'DiscreteUniform')
  v = unidinv(q, d.n);
else
  error('Adytum:InvalidArgument', 'icdf: unsupported distribution type');
end
end

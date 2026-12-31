function d = makedist(name, varargin)
% MAKEDIST  Construct a probability distribution descriptor struct.
% D = MAKEDIST('Normal',MU,SIGMA) or D = MAKEDIST('Normal','mu',MU,
% 'sigma',SIGMA) returns a struct with field Type and the distribution
% parameters. Supported types (case-insensitive): Normal(mu,sigma),
% Uniform(a,b), Exponential(mu), Gamma(a,b), Beta(a,b), Weibull(a,b),
% Rayleigh(sigma), ChiSquare(v), T(v), F(v1,v2), Lognormal(mu,sigma),
% Poisson(lambda), Binomial(n,p), NegativeBinomial(r,p), Geometric(p),
% DiscreteUniform(n). Parameter names are also accepted as name-value
% pairs; omitted parameters use the standard defaults (Normal 0,1;
% Uniform 0,1; Exponential 1; Gamma/Beta/Weibull 1,1; ...).
if nargin < 1 || ~(ischar(name) || isstring(name))
  error('Adytum:InvalidArgument', 'makedist: distribution name must be text');
end
key = lower(char(name));
if strcmp(key, 'chi2') || strcmp(key, 'chi-square')
  key = 'chisquare';
elseif strcmp(key, 'studentt') || strcmp(key, 'student')
  key = 't';
elseif strcmp(key, 'nbin') || strcmp(key, 'negative binomial')
  key = 'negativebinomial';
elseif strcmp(key, 'binom') || strcmp(key, 'bino')
  key = 'binomial';
elseif strcmp(key, 'norm')
  key = 'normal';
elseif strcmp(key, 'exp')
  key = 'exponential';
elseif strcmp(key, 'unid') || strcmp(key, 'discrete uniform')
  key = 'discreteuniform';
end
args = varargin;
if strcmp(key, 'normal')
  tp = 'Normal'; fields = {'mu', 'sigma'}; vals = [0, 1];
elseif strcmp(key, 'uniform')
  tp = 'Uniform'; fields = {'a', 'b'}; vals = [0, 1];
elseif strcmp(key, 'exponential')
  tp = 'Exponential'; fields = {'mu'}; vals = 1;
elseif strcmp(key, 'gamma')
  tp = 'Gamma'; fields = {'a', 'b'}; vals = [1, 1];
elseif strcmp(key, 'beta')
  tp = 'Beta'; fields = {'a', 'b'}; vals = [1, 1];
elseif strcmp(key, 'weibull')
  tp = 'Weibull'; fields = {'a', 'b'}; vals = [1, 1];
elseif strcmp(key, 'rayleigh')
  tp = 'Rayleigh'; fields = {'sigma'}; vals = 1;
elseif strcmp(key, 'chisquare')
  tp = 'ChiSquare'; fields = {'v'}; vals = 1;
elseif strcmp(key, 't')
  tp = 'T'; fields = {'v'}; vals = 1;
elseif strcmp(key, 'f')
  tp = 'F'; fields = {'v1', 'v2'}; vals = [1, 1];
elseif strcmp(key, 'lognormal')
  tp = 'Lognormal'; fields = {'mu', 'sigma'}; vals = [0, 1];
elseif strcmp(key, 'poisson')
  tp = 'Poisson'; fields = {'lambda'}; vals = 1;
elseif strcmp(key, 'binomial')
  tp = 'Binomial'; fields = {'n', 'p'}; vals = [1, 0.5];
elseif strcmp(key, 'negativebinomial')
  tp = 'NegativeBinomial'; fields = {'r', 'p'}; vals = [1, 0.5];
elseif strcmp(key, 'geometric')
  tp = 'Geometric'; fields = {'p'}; vals = 0.5;
elseif strcmp(key, 'discreteuniform')
  tp = 'DiscreteUniform'; fields = {'n'}; vals = 1;
else
  error('Adytum:InvalidArgument', 'makedist: unknown distribution name');
end
if ~isempty(args) && (ischar(args{1}) || isstring(args{1}))
  if mod(numel(args), 2) ~= 0
    error('Adytum:InvalidArgument', 'makedist: name-value parameters must come in pairs');
  end
  j = 1;
  while j <= numel(args)
    canon = md_canon(tp, args{j});
    idx = 0;
    for k = 1:numel(fields)
      if strcmp(fields{k}, canon)
        idx = k;
      end
    end
    if idx == 0
      error('Adytum:InvalidArgument', 'makedist: unknown parameter name');
    end
    v = args{j + 1};
    if ~isnumeric(v) || numel(v) ~= 1 || ~isreal(v)
      error('Adytum:InvalidArgument', 'makedist: parameters must be real numeric scalars');
    end
    vals(idx) = double(v);
    j = j + 2;
  end
else
  if numel(args) > numel(fields)
    error('Adytum:InvalidArgument', 'makedist: too many positional parameters');
  end
  for k = 1:numel(args)
    v = args{k};
    if ~isnumeric(v) || numel(v) ~= 1 || ~isreal(v)
      error('Adytum:InvalidArgument', 'makedist: parameters must be real numeric scalars');
    end
    vals(k) = double(v);
  end
end
switch tp
  case 'Normal'
    if vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: sigma must be positive');
    end
    d = struct('Type', 'Normal', 'mu', vals(1), 'sigma', vals(2));
  case 'Uniform'
    if vals(1) >= vals(2)
      error('Adytum:InvalidArgument', 'makedist: uniform requires a < b');
    end
    d = struct('Type', 'Uniform', 'a', vals(1), 'b', vals(2));
  case 'Exponential'
    if vals(1) <= 0
      error('Adytum:InvalidArgument', 'makedist: mu must be positive');
    end
    d = struct('Type', 'Exponential', 'mu', vals(1));
  case 'Gamma'
    if vals(1) <= 0 || vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: gamma parameters must be positive');
    end
    d = struct('Type', 'Gamma', 'a', vals(1), 'b', vals(2));
  case 'Beta'
    if vals(1) <= 0 || vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: beta parameters must be positive');
    end
    d = struct('Type', 'Beta', 'a', vals(1), 'b', vals(2));
  case 'Weibull'
    if vals(1) <= 0 || vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: weibull parameters must be positive');
    end
    d = struct('Type', 'Weibull', 'a', vals(1), 'b', vals(2));
  case 'Rayleigh'
    if vals(1) <= 0
      error('Adytum:InvalidArgument', 'makedist: sigma must be positive');
    end
    d = struct('Type', 'Rayleigh', 'sigma', vals(1));
  case 'ChiSquare'
    if vals(1) <= 0
      error('Adytum:InvalidArgument', 'makedist: v must be positive');
    end
    d = struct('Type', 'ChiSquare', 'v', vals(1));
  case 'T'
    if vals(1) <= 0
      error('Adytum:InvalidArgument', 'makedist: v must be positive');
    end
    d = struct('Type', 'T', 'v', vals(1));
  case 'F'
    if vals(1) <= 0 || vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: F parameters must be positive');
    end
    d = struct('Type', 'F', 'v1', vals(1), 'v2', vals(2));
  case 'Lognormal'
    if vals(2) <= 0
      error('Adytum:InvalidArgument', 'makedist: sigma must be positive');
    end
    d = struct('Type', 'Lognormal', 'mu', vals(1), 'sigma', vals(2));
  case 'Poisson'
    if vals(1) <= 0
      error('Adytum:InvalidArgument', 'makedist: lambda must be positive');
    end
    d = struct('Type', 'Poisson', 'lambda', vals(1));
  case 'Binomial'
    if vals(1) < 0 || floor(vals(1)) ~= vals(1) || vals(2) < 0 || vals(2) > 1
      error('Adytum:InvalidArgument', 'makedist: binomial requires integer n >= 0 and 0 <= p <= 1');
    end
    d = struct('Type', 'Binomial', 'n', vals(1), 'p', vals(2));
  case 'NegativeBinomial'
    if vals(1) <= 0 || vals(2) <= 0 || vals(2) > 1
      error('Adytum:InvalidArgument', 'makedist: negative binomial requires r > 0 and 0 < p <= 1');
    end
    d = struct('Type', 'NegativeBinomial', 'r', vals(1), 'p', vals(2));
  case 'Geometric'
    if vals(1) <= 0 || vals(1) > 1
      error('Adytum:InvalidArgument', 'makedist: geometric requires 0 < p <= 1');
    end
    d = struct('Type', 'Geometric', 'p', vals(1));
  case 'DiscreteUniform'
    if vals(1) < 1 || floor(vals(1)) ~= vals(1)
      error('Adytum:InvalidArgument', 'makedist: discrete uniform requires integer n >= 1');
    end
    d = struct('Type', 'DiscreteUniform', 'n', vals(1));
end
end

function c = md_canon(tp, name)
if ~(ischar(name) || isstring(name))
  error('Adytum:InvalidArgument', 'makedist: parameter names must be text');
end
n = lower(char(name));
if strcmp(tp, 'Normal') || strcmp(tp, 'Lognormal')
  if strcmp(n, 'mean'), c = 'mu'; return; end
  if strcmp(n, 'std') || strcmp(n, 'sd'), c = 'sigma'; return; end
elseif strcmp(tp, 'Uniform')
  if strcmp(n, 'lower'), c = 'a'; return; end
  if strcmp(n, 'upper'), c = 'b'; return; end
elseif strcmp(tp, 'ChiSquare') || strcmp(tp, 'T')
  if strcmp(n, 'nu') || strcmp(n, 'df'), c = 'v'; return; end
elseif strcmp(tp, 'F')
  if strcmp(n, 'd1') || strcmp(n, 'nu1'), c = 'v1'; return; end
  if strcmp(n, 'd2') || strcmp(n, 'nu2'), c = 'v2'; return; end
elseif strcmp(tp, 'Poisson')
  if strcmp(n, 'lam'), c = 'lambda'; return; end
end
c = n;
end

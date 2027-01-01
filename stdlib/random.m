function r = random(varargin)
% RANDOM  Random samples from a named probability distribution.
%   R = RANDOM(NAME, A, B, ...) draws samples from the distribution NAME
%   using the same parameter order as MAKEDIST (Normal mu,sigma; Uniform
%   a,b; Exponential mu; Gamma a,b; Beta a,b; Weibull a,b; Rayleigh sigma;
%   ChiSquare v; T v; F v1,v2; Lognormal mu,sigma; Poisson lambda;
%   Binomial n,p; NegativeBinomial r,p; Geometric p; DiscreteUniform n).
%   Optional trailing size arguments (M,N,...) or a size vector set the
%   output shape; without them the shape follows any non-scalar parameter.
%   R = RANDOM(PD) samples from a MAKEDIST descriptor PD.
if nargin < 1
    error('Adytum:InvalidArgument', 'random: distribution name or descriptor required');
end
first = varargin{1};
if isstruct(first) && isfield(first, 'Type')
    d = first;
    rest = varargin(2:end);
    params = rd_descriptor_params(d);
    psz = [];
    for k = 1:numel(params)
        if numel(params{k}) > 1
            if isempty(psz)
                psz = size(params{k});
            elseif ~isequal(psz, size(params{k}))
                error('Adytum:DimensionsMismatch', 'random: parameter arrays must have matching sizes');
            end
        end
    end
elseif ischar(first) || isstring(first)
    name = char(first);
    key = lower(name);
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
    if strcmp(key, 'normal') || strcmp(key, 'uniform') || strcmp(key, 'gamma') || ...
            strcmp(key, 'beta') || strcmp(key, 'weibull') || strcmp(key, 'lognormal') || ...
            strcmp(key, 'f') || strcmp(key, 'binomial') || strcmp(key, 'negativebinomial')
        np = 2;
    elseif strcmp(key, 'exponential') || strcmp(key, 'rayleigh') || ...
            strcmp(key, 'chisquare') || strcmp(key, 't') || strcmp(key, 'poisson') || ...
            strcmp(key, 'geometric') || strcmp(key, 'discreteuniform')
        np = 1;
    else
        error('Adytum:InvalidArgument', 'random: unknown distribution name');
    end
    if nargin - 1 < np
        error('Adytum:InvalidArgument', 'random: not enough distribution parameters');
    end
    params = varargin(2:1 + np);
    rest = varargin(2 + np:end);
    if np == 1
        d = makedist(name, params{1});
    else
        d = makedist(name, params{1}, params{2});
    end
    psz = [];
    for k = 1:numel(params)
        if ~isnumeric(params{k})
            error('Adytum:InvalidArgument', 'random: distribution parameters must be numeric');
        end
        if numel(params{k}) > 1
            if isempty(psz)
                psz = size(params{k});
            elseif ~isequal(psz, size(params{k}))
                error('Adytum:DimensionsMismatch', 'random: parameter arrays must have matching sizes');
            end
        end
    end
else
    error('Adytum:InvalidArgument', 'random: distribution name or descriptor required');
end
if isempty(rest)
    if isempty(psz)
        sz = [1 1];
    else
        sz = psz;
    end
else
    sz = rd_parse_size(rest);
    if ~isempty(psz) && ~isequal(psz, sz)
        error('Adytum:DimensionsMismatch', 'random: parameter size and requested size differ');
    end
end
if numel(sz) == 1
    sz = [sz sz];
end
n = prod(sz);
u = rand(n, 1);
u = reshape(u, sz);
r = icdf(d, u);
end

function params = rd_descriptor_params(d)
tp = d.Type;
if strcmp(tp, 'Normal')
    params = {d.mu, d.sigma};
elseif strcmp(tp, 'Uniform')
    params = {d.a, d.b};
elseif strcmp(tp, 'Exponential')
    params = {d.mu};
elseif strcmp(tp, 'Gamma')
    params = {d.a, d.b};
elseif strcmp(tp, 'Beta')
    params = {d.a, d.b};
elseif strcmp(tp, 'Weibull')
    params = {d.a, d.b};
elseif strcmp(tp, 'Rayleigh')
    params = {d.sigma};
elseif strcmp(tp, 'ChiSquare')
    params = {d.v};
elseif strcmp(tp, 'T')
    params = {d.v};
elseif strcmp(tp, 'F')
    params = {d.v1, d.v2};
elseif strcmp(tp, 'Lognormal')
    params = {d.mu, d.sigma};
elseif strcmp(tp, 'Poisson')
    params = {d.lambda};
elseif strcmp(tp, 'Binomial')
    params = {d.n, d.p};
elseif strcmp(tp, 'NegativeBinomial')
    params = {d.r, d.p};
elseif strcmp(tp, 'Geometric')
    params = {d.p};
elseif strcmp(tp, 'DiscreteUniform')
    params = {d.n};
else
    error('Adytum:InvalidArgument', 'random: unsupported distribution descriptor');
end
end

function sz = rd_parse_size(args)
if numel(args) == 1
    v = args{1};
    if ~isnumeric(v) || isempty(v) || ~isreal(v) || any(~isfinite(v))
        error('Adytum:InvalidArgument', 'random: size must be positive integers');
    end
    if numel(v) == 1
        v = [v v];
    end
    sz = double(v(:).');
else
    sz = zeros(1, numel(args));
    for k = 1:numel(args)
        v = args{k};
        if ~isnumeric(v) || numel(v) ~= 1 || ~isreal(v) || ~isfinite(v)
            error('Adytum:InvalidArgument', 'random: size arguments must be positive integers');
        end
        sz(k) = double(v);
    end
end
if any(sz < 1) || any(sz ~= floor(sz))
    error('Adytum:InvalidArgument', 'random: size must be positive integers');
end
end

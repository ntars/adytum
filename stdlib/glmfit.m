function [b, dev, stats] = glmfit(X, y, distr, varargin)
% GLMFIT  Generalized linear model fit via iteratively reweighted least squares.
%   B = GLMFIT(X, Y, DISTR) fits a generalized linear model with design
%   matrix X and response Y.  DISTR may be 'normal' (identity link),
%   'binomial' (logit link) or 'poisson' (log link), or a struct with fields
%   Distribution and Link.  [B, DEV, STATS] = GLMFIT(...) also returns the
%   residual deviance and a stats struct (beta, dfe, s, sfit, covb, se, t,
%   p, resid, fitted, dev).
%
%   Name-value options: 'Link' selects 'identity', 'log' or 'logit';
%   'BinomialSize' gives the number of trials per row for binomial data;
%   'Constant' accepts 'on' or 'off' (off omits the constant coefficient).
%   Binomial Y may be a proportion vector in [0,1], a count vector with
%   BinomialSize, or an N-by-2 matrix [successes trials].
if nargin < 2
    error('Adytum:InvalidArgument', 'glmfit: requires X and y');
end
if ~isnumeric(X) || isempty(X) || ndims(X) > 2
    error('Adytum:InvalidArgument', 'glmfit: X must be a nonempty numeric matrix');
end
if isvector(X)
    X = X(:);
end
[n, p] = size(X);
if any(~isfinite(X))
    error('Adytum:InvalidArgument', 'glmfit: X must contain only finite values');
end
if nargin < 3 || isempty(distr)
    distr = 'normal';
end
link_opt = '';
binom_size = [];
constant_opt = '';
if isstruct(distr)
    if isfield(distr, 'Distribution')
        dname = char(distr.Distribution);
    else
        error('Adytum:InvalidArgument', 'glmfit: distribution struct requires Distribution');
    end
    if isfield(distr, 'Link') && ~isempty(distr.Link)
        link_opt = char(distr.Link);
    end
elseif ischar(distr) || isstring(distr)
    dname = char(distr);
else
    error('Adytum:InvalidArgument', 'glmfit: distribution must be text or a struct');
end
i = 1;
while i <= numel(varargin)
    if i + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'glmfit: options must be name-value pairs');
    end
    key = varargin{i};
    if ~(ischar(key) || isstring(key))
        error('Adytum:InvalidArgument', 'glmfit: options must be name-value pairs');
    end
    key = lower(char(key));
    val = varargin{i + 1};
    if strcmp(key, 'link')
        if ~(ischar(val) || isstring(val))
            error('Adytum:InvalidArgument', 'glmfit: Link must be text');
        end
        link_opt = char(val);
    elseif strcmp(key, 'binomialsize')
        if ~isnumeric(val) || isempty(val) || any(~isfinite(val)) || any(val <= 0)
            error('Adytum:InvalidArgument', 'glmfit: BinomialSize must be positive');
        end
        binom_size = double(val(:));
    elseif strcmp(key, 'constant')
        if ischar(val) || isstring(val)
            cv = lower(char(val));
            if ~strcmp(cv, 'on') && ~strcmp(cv, 'off')
                error('Adytum:InvalidArgument', 'glmfit: Constant must be ''on'' or ''off''');
            end
            constant_opt = cv;
        elseif islogical(val) && isscalar(val)
            constant_opt = 'off';
            if val
                constant_opt = 'on';
            end
        else
            error('Adytum:InvalidArgument', 'glmfit: Constant must be ''on'' or ''off''');
        end
    else
        error('Adytum:InvalidArgument', 'glmfit: unknown option ''%s''', char(key));
    end
    i = i + 2;
end
if strcmp(constant_opt, 'on')
    has_const = false;
    for j = 1:p
        if all(X(:, j) == X(1, j))
            has_const = true;
            break;
        end
    end
    if ~has_const
        X = [ones(n, 1), X];
        p = size(X, 2);
    end
end
% 'Constant','off' reports slopes with the constant term projected out:
% fit an intercept internally, then drop the intercept coefficient.
drop_intercept = strcmp(constant_opt, 'off');
if drop_intercept
    X = [ones(n, 1), X];
    p = size(X, 2);
end
dkey = lower(dname);
if strcmp(dkey, 'gaussian')
    dkey = 'normal';
elseif strcmp(dkey, 'binomial')
    dkey = 'binomial';
end
if strcmp(dkey, 'normal')
    if isempty(link_opt), link_opt = 'identity'; end
    if ~strcmpi(link_opt, 'identity')
        error('Adytum:InvalidArgument', 'glmfit: normal distribution supports identity link only');
    end
    if ~isnumeric(y) || ~isvector(y) || numel(y) ~= n
        error('Adytum:InvalidArgument', 'glmfit: y must be a vector with one entry per row of X');
    end
    yv = double(y(:));
    if any(~isfinite(yv))
        error('Adytum:InvalidArgument', 'glmfit: y must contain only finite values');
    end
    b = X \ yv;
    b = b(:);
    mu = X * b;
    resid = yv - mu;
    dev = sum(resid .* resid);
    dfe = n - p;
    if dfe > 0
        s = sqrt(dev / dfe);
    else
        s = NaN;
    end
    XtX = X' * X;
    if rcond(XtX) == 0
        error('Adytum:SingularMatrix', 'glmfit: design matrix is rank deficient');
    end
    covb = (s * s) * inv(XtX);
    [se, tstat, pval] = gl_stats(b, covb, dfe);
    stats = struct('beta', b, 'dfe', dfe, 's', s, 'sfit', s, ...
        'covb', covb, 'se', se, 't', tstat, 'p', pval, ...
        'resid', resid, 'fitted', mu, 'dev', dev);
    if drop_intercept
        [b, dev, stats] = strip_constant(b, dev, stats);
    end
    return;
elseif strcmp(dkey, 'binomial')
    if isempty(link_opt), link_opt = 'logit'; end
    if ~strcmpi(link_opt, 'logit')
        error('Adytum:InvalidArgument', 'glmfit: binomial distribution supports logit link only');
    end
    if ~isnumeric(y) || ndims(y) > 2
        error('Adytum:InvalidArgument', 'glmfit: invalid binomial response');
    end
    if size(y, 2) == 2 && size(y, 1) == n
        k = double(y(:, 1));
        trials = double(y(:, 2));
    else
        if ~isvector(y) || numel(y) ~= n
            error('Adytum:InvalidArgument', 'glmfit: y must have one entry per row of X');
        end
        k = double(y(:));
        if isempty(binom_size)
            trials = ones(n, 1);
        elseif numel(binom_size) == 1
            trials = binom_size * ones(n, 1);
        elseif numel(binom_size) == n
            trials = binom_size;
        else
            error('Adytum:DimensionMismatch', 'glmfit: BinomialSize must be scalar or length n');
        end
    end
    if any(~isfinite(k)) || any(~isfinite(trials))
        error('Adytum:InvalidArgument', 'glmfit: binomial data must be finite');
    end
    if any(trials <= 0) || any(k < 0) || any(k > trials)
        error('Adytum:InvalidArgument', 'glmfit: binomial counts must satisfy 0 <= k <= trials');
    end
    prop = k ./ trials;
    if isempty(binom_size) && size(y, 2) ~= 2 && any(prop > 1)
        error('Adytum:InvalidArgument', 'glmfit: binomial proportions must lie in [0,1]');
    end
    b = zeros(p, 1);
    XtWX = eye(p);
    W = eye(n);
    mu = zeros(n, 1);
    for it = 1:100
        eta = X * b;
        mu = 1 ./ (1 + exp(-eta));
        mu = min(max(mu, 1e-12), 1 - 1e-12);
        w = trials .* mu .* (1 - mu);
        z = eta + (prop - mu) ./ (mu .* (1 - mu));
        W = diag(w);
        XtWX = X' * W * X;
        if rcond(XtWX) == 0
            error('Adytum:SingularMatrix', 'glmfit: weighted design matrix is rank deficient');
        end
        bnew = XtWX \ (X' * W * z);
        if max(abs(bnew - b)) < 1e-10
            b = bnew;
            break;
        end
        b = bnew;
    end
    eta = X * b;
    mu = 1 ./ (1 + exp(-eta));
    mu = min(max(mu, 1e-12), 1 - 1e-12);
    w = trials .* mu .* (1 - mu);
    W = diag(w);
    XtWX = X' * W * X;
    dev = 0;
    for j = 1:n
        if k(j) > 0
            dev = dev + 2 * k(j) * log(k(j) / (trials(j) * mu(j)));
        end
        if k(j) < trials(j)
            dev = dev + 2 * (trials(j) - k(j)) * log((trials(j) - k(j)) / (trials(j) * (1 - mu(j))));
        end
    end
    dfe = n - p;
    covb = inv(XtWX);
    [se, tstat, pval] = gl_stats(b, covb, dfe);
    resid = prop - mu;
    stats = struct('beta', b, 'dfe', dfe, 's', 1, 'sfit', 1, ...
        'covb', covb, 'se', se, 't', tstat, 'p', pval, ...
        'resid', resid, 'fitted', mu, 'dev', dev);
    if drop_intercept
        [b, dev, stats] = strip_constant(b, dev, stats);
    end
    return;
elseif strcmp(dkey, 'poisson')
    if isempty(link_opt), link_opt = 'log'; end
    if ~strcmpi(link_opt, 'log')
        error('Adytum:InvalidArgument', 'glmfit: poisson distribution supports log link only');
    end
    if ~isnumeric(y) || ~isvector(y) || numel(y) ~= n
        error('Adytum:InvalidArgument', 'glmfit: y must be a vector with one entry per row of X');
    end
    yv = double(y(:));
    if any(~isfinite(yv)) || any(yv < 0)
        error('Adytum:InvalidArgument', 'glmfit: poisson responses must be finite and nonnegative');
    end
    b = zeros(p, 1);
    if sum(yv) > 0
        b(1) = log(mean(yv));
    end
    mu = zeros(n, 1);
    XtWX = eye(p);
    for it = 1:100
        eta = X * b;
        eta = min(max(eta, -30), 30);
        mu = exp(eta);
        w = mu;
        z = eta + (yv - mu) ./ mu;
        W = diag(w);
        XtWX = X' * W * X;
        if rcond(XtWX) == 0
            error('Adytum:SingularMatrix', 'glmfit: weighted design matrix is rank deficient');
        end
        bnew = XtWX \ (X' * W * z);
        if max(abs(bnew - b)) < 1e-10
            b = bnew;
            break;
        end
        b = bnew;
    end
    eta = X * b;
    eta = min(max(eta, -30), 30);
    mu = exp(eta);
    w = mu;
    W = diag(w);
    XtWX = X' * W * X;
    dev = 0;
    for j = 1:n
        if yv(j) > 0
            dev = dev + 2 * yv(j) * log(yv(j) / mu(j));
        end
        dev = dev + 2 * (mu(j) - yv(j));
    end
    dfe = n - p;
    covb = inv(XtWX);
    [se, tstat, pval] = gl_stats(b, covb, dfe);
    resid = yv - mu;
    stats = struct('beta', b, 'dfe', dfe, 's', 1, 'sfit', 1, ...
        'covb', covb, 'se', se, 't', tstat, 'p', pval, ...
        'resid', resid, 'fitted', mu, 'dev', dev);
    if drop_intercept
        [b, dev, stats] = strip_constant(b, dev, stats);
    end
    return;
else
    error('Adytum:InvalidArgument', 'glmfit: unsupported distribution ''%s''', dname);
end
end

function [b, dev, stats] = strip_constant(b, dev, stats)
b = b(2:end);
stats.beta = b;
if isfield(stats, 'covb')
    stats.covb = stats.covb(2:end, 2:end);
end
if isfield(stats, 'se')
    stats.se = stats.se(2:end);
    stats.t = stats.t(2:end);
    stats.p = stats.p(2:end);
end
end

function [se, tstat, pval] = gl_stats(b, covb, dfe)
se = sqrt(diag(covb));
se = se(:);
tstat = b ./ se;
pval = zeros(size(tstat));
if dfe > 0
    for k = 1:numel(tstat)
        if isfinite(tstat(k)) && isfinite(se(k)) && se(k) > 0
            pval(k) = 2 * (1 - tcdf(abs(tstat(k)), dfe));
        else
            pval(k) = NaN;
        end
    end
else
    pval(:) = NaN;
end
end

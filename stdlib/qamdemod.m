function z = qamdemod(y, M, varargin)
% QAMDEMOD  Quadrature amplitude demodulation (square QAM).
% Z = QAMDEMOD(Y,M) maps complex received symbols to the nearest points of
% the same square QAM constellation used by QAMMOD and returns integer
% symbols 0..M-1 (or a bit column when 'OutputType','bit'). Options:
% 'SymbolOrder' ('gray' | 'binary'), 'UnitAveragePower' (false | true),
% 'OutputType' ('integer' | 'bit'), 'PlotConstellation' (ignored).
if nargin < 2
  error('Adytum:InvalidArgument', 'qamdemod: requires Y and M');
end
M = double(M);
if numel(M) ~= 1 || ~isfinite(M) || floor(M) ~= M || M < 4
  error('Adytum:InvalidArgument', 'qamdemod: M must be an integer >= 4');
end
L = sqrt(M);
if abs(L - round(L)) > 1e-12
  error('Adytum:InvalidArgument', 'qamdemod: M must be a square of a power of two');
end
L = round(L);
lg = log2(L);
if abs(lg - round(lg)) > 1e-12
  error('Adytum:InvalidArgument', 'qamdemod: M must be a square of a power of two');
end
k = 2 * round(lg);
order = 'gray';
unitpow = false;
outputtype = 'integer';
j = 1;
while j <= numel(varargin)
  if j + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'qamdemod: missing option value');
  end
  name = lower(char(varargin{j}));
  val = varargin{j + 1};
  if strcmp(name, 'symbolorder')
    order = lower(char(val));
  elseif strcmp(name, 'unitaveragepower')
    unitpow = logical(val);
  elseif strcmp(name, 'outputtype')
    outputtype = lower(char(val));
  elseif strcmp(name, 'plotconstellation')
    % Headless runtime: constellation plotting is a no-op.
  else
    error('Adytum:InvalidArgument', 'qamdemod: unknown option');
  end
  j = j + 2;
end
if ~strcmp(order, 'gray') && ~strcmp(order, 'binary')
  error('Adytum:InvalidArgument', 'qamdemod: SymbolOrder must be gray or binary');
end
if ~strcmp(outputtype, 'integer') && ~strcmp(outputtype, 'bit')
  error('Adytum:InvalidArgument', 'qamdemod: OutputType must be integer or bit');
end
if ~isnumeric(y)
  error('Adytum:InvalidArgument', 'qamdemod: input must be numeric');
end
scale = 1;
if unitpow
  scale = sqrt(2 * (M - 1) / 3);
end
C = zeros(1, M);
for s = 0:M-1
  if strcmp(order, 'gray')
    g = bitxor(s, floor(s / 2));
  else
    g = s;
  end
  hi = floor(g / L);
  lo = mod(g, L);
  C(s + 1) = ((2 * hi - (L - 1)) + 1i * (2 * lo - (L - 1))) / scale;
end
yv = y(:);
idx = zeros(numel(yv), 1);
for n = 1:numel(yv)
  best = Inf;
  bi = 0;
  for s = 1:M
    d = abs(yv(n) - C(s))^2;
    if d < best
      best = d;
      bi = s - 1;
    end
  end
  idx(n) = bi;
end
if strcmp(outputtype, 'bit')
  out = zeros(numel(idx) * k, 1);
  for n = 1:numel(idx)
    v = idx(n);
    for b = 1:k
      out((n - 1) * k + b) = mod(floor(v / 2^(k - b)), 2);
    end
  end
  z = out;
else
  z = reshape(idx, size(y));
end
end

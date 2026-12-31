function y = qammod(x, M, varargin)
% QAMMOD  Quadrature amplitude modulation (square QAM).
% Y = QAMMOD(X,M) maps integer symbols 0..M-1 (M = 2^(2k), e.g. 4, 16, 64)
% to a square QAM constellation with odd-integer levels. The default symbol
% order is 'gray'; the default constellation is unscaled (average power
% 2*(M-1)/3). Use 'UnitAveragePower',true to normalize it to power 1.
% Name-value options: 'SymbolOrder' ('gray' | 'binary'), 'UnitAveragePower'
% (false | true), 'InputType' ('integer' | 'bit'), and 'PlotConstellation'
% (accepted as a headless no-op). With 'InputType','bit', X is a vector of
% k=log2(M) bits per symbol (MSB first) and the result is a column vector.
if nargin < 2
  error('Adytum:InvalidArgument', 'qammod: requires X and M');
end
M = double(M);
if numel(M) ~= 1 || ~isfinite(M) || floor(M) ~= M || M < 4
  error('Adytum:InvalidArgument', 'qammod: M must be an integer >= 4');
end
L = sqrt(M);
if abs(L - round(L)) > 1e-12
  error('Adytum:InvalidArgument', 'qammod: M must be a square of a power of two');
end
L = round(L);
lg = log2(L);
if abs(lg - round(lg)) > 1e-12
  error('Adytum:InvalidArgument', 'qammod: M must be a square of a power of two');
end
k = 2 * round(lg);
order = 'gray';
unitpow = false;
inputtype = 'integer';
j = 1;
while j <= numel(varargin)
  if j + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'qammod: missing option value');
  end
  name = lower(char(varargin{j}));
  val = varargin{j + 1};
  if strcmp(name, 'symbolorder')
    order = lower(char(val));
  elseif strcmp(name, 'unitaveragepower')
    unitpow = logical(val);
  elseif strcmp(name, 'inputtype')
    inputtype = lower(char(val));
  elseif strcmp(name, 'plotconstellation')
    % Headless runtime: constellation plotting is a no-op.
  else
    error('Adytum:InvalidArgument', 'qammod: unknown option');
  end
  j = j + 2;
end
if ~strcmp(order, 'gray') && ~strcmp(order, 'binary')
  error('Adytum:InvalidArgument', 'qammod: SymbolOrder must be gray or binary');
end
if ~strcmp(inputtype, 'integer') && ~strcmp(inputtype, 'bit')
  error('Adytum:InvalidArgument', 'qammod: InputType must be integer or bit');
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
  C(s + 1) = (2 * hi - (L - 1)) + 1i * (2 * lo - (L - 1));
end
C = C / scale;
if strcmp(inputtype, 'bit')
  xb = double(x(:));
  if mod(numel(xb), k) ~= 0
    error('Adytum:InvalidArgument', 'qammod: bit input length must be a multiple of log2(M)');
  end
  if any(xb ~= 0 & xb ~= 1)
    error('Adytum:InvalidArgument', 'qammod: bit input must contain 0 or 1');
  end
  ns = numel(xb) / k;
  sym = zeros(ns, 1);
  for n = 1:ns
    v = 0;
    for b = 1:k
      v = v * 2 + xb((n - 1) * k + b);
    end
    sym(n) = v;
  end
  y = C(sym + 1);
  y = y(:);
  return;
end
if ~isnumeric(x) || ~isreal(x)
  error('Adytum:InvalidArgument', 'qammod: integer symbols must be real numeric');
end
if any(x(:) < 0) || any(x(:) >= M) || any(x(:) ~= floor(x(:)))
  error('Adytum:InvalidArgument', 'qammod: symbols must be integers in 0..M-1');
end
s = double(x(:));
y = reshape(C(s + 1), size(x));
end

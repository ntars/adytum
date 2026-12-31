function y = pskmod(x, M, varargin)
% PSKMOD  Phase shift keying modulation.
% Y = PSKMOD(X,M) maps integer symbols 0..M-1 to exp(1i*(2*pi*x/M)) using
% binary symbol order by default. Options: 'SymbolOrder' ('binary' default
% | 'gray', M a power of two), 'PhaseOffset' (radians, default 0),
% 'InputType' ('integer' default | 'bit', k=log2(M) bits per symbol),
% 'PlotConstellation' (accepted, headless no-op). Bit input returns a
% column vector; integer input preserves the shape of X.
if nargin < 2
  error('Adytum:InvalidArgument', 'pskmod: requires X and M');
end
M = double(M);
if numel(M) ~= 1 || ~isfinite(M) || floor(M) ~= M || M < 2
  error('Adytum:InvalidArgument', 'pskmod: M must be an integer >= 2');
end
order = 'binary';
phase = 0;
inputtype = 'integer';
j = 1;
while j <= numel(varargin)
  if j + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'pskmod: missing option value');
  end
  name = lower(char(varargin{j}));
  val = varargin{j + 1};
  if strcmp(name, 'symbolorder')
    order = lower(char(val));
  elseif strcmp(name, 'phaseoffset')
    phase = double(val);
  elseif strcmp(name, 'inputtype')
    inputtype = lower(char(val));
  elseif strcmp(name, 'plotconstellation')
    % Headless runtime: constellation plotting is a no-op.
  else
    error('Adytum:InvalidArgument', 'pskmod: unknown option');
  end
  j = j + 2;
end
if ~strcmp(order, 'gray') && ~strcmp(order, 'binary')
  error('Adytum:InvalidArgument', 'pskmod: SymbolOrder must be binary or gray');
end
if ~strcmp(inputtype, 'integer') && ~strcmp(inputtype, 'bit')
  error('Adytum:InvalidArgument', 'pskmod: InputType must be integer or bit');
end
lg = log2(M);
ispow2 = abs(lg - round(lg)) < 1e-12;
if strcmp(order, 'gray') && ~ispow2
  error('Adytum:InvalidArgument', 'pskmod: gray order requires M to be a power of two');
end
if strcmp(inputtype, 'bit') && ~ispow2
  error('Adytum:InvalidArgument', 'pskmod: bit input requires M to be a power of two');
end
C = zeros(1, M);
for s = 0:M-1
  if strcmp(order, 'gray')
    g = bitxor(s, floor(s / 2));
  else
    g = s;
  end
  C(s + 1) = exp(1i * (2 * pi * g / M + phase));
end
if strcmp(inputtype, 'bit')
  k = round(lg);
  xb = double(x(:));
  if mod(numel(xb), k) ~= 0
    error('Adytum:InvalidArgument', 'pskmod: bit input length must be a multiple of log2(M)');
  end
  if any(xb ~= 0 & xb ~= 1)
    error('Adytum:InvalidArgument', 'pskmod: bit input must contain 0 or 1');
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
  error('Adytum:InvalidArgument', 'pskmod: integer symbols must be real numeric');
end
if any(x(:) < 0) || any(x(:) >= M) || any(x(:) ~= floor(x(:)))
  error('Adytum:InvalidArgument', 'pskmod: symbols must be integers in 0..M-1');
end
s = double(x(:));
y = reshape(C(s + 1), size(x));
end

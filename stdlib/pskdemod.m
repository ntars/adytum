function z = pskdemod(y, M, varargin)
% PSKDEMOD  Phase shift keying demodulation.
% Z = PSKDEMOD(Y,M) recovers the nearest PSK symbol from complex samples Y
% and returns integer symbols 0..M-1 (or a bit column with
% 'OutputType','bit'). Options: 'SymbolOrder' ('binary' default | 'gray'),
% 'PhaseOffset' (radians, default 0), 'OutputType' ('integer' | 'bit'),
% 'PlotConstellation' (ignored).
if nargin < 2
  error('Adytum:InvalidArgument', 'pskdemod: requires Y and M');
end
M = double(M);
if numel(M) ~= 1 || ~isfinite(M) || floor(M) ~= M || M < 2
  error('Adytum:InvalidArgument', 'pskdemod: M must be an integer >= 2');
end
order = 'binary';
phase = 0;
outputtype = 'integer';
j = 1;
while j <= numel(varargin)
  if j + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'pskdemod: missing option value');
  end
  name = lower(char(varargin{j}));
  val = varargin{j + 1};
  if strcmp(name, 'symbolorder')
    order = lower(char(val));
  elseif strcmp(name, 'phaseoffset')
    phase = double(val);
  elseif strcmp(name, 'outputtype')
    outputtype = lower(char(val));
  elseif strcmp(name, 'plotconstellation')
    % Headless runtime: constellation plotting is a no-op.
  else
    error('Adytum:InvalidArgument', 'pskdemod: unknown option');
  end
  j = j + 2;
end
if ~strcmp(order, 'gray') && ~strcmp(order, 'binary')
  error('Adytum:InvalidArgument', 'pskdemod: SymbolOrder must be binary or gray');
end
if ~strcmp(outputtype, 'integer') && ~strcmp(outputtype, 'bit')
  error('Adytum:InvalidArgument', 'pskdemod: OutputType must be integer or bit');
end
if ~isnumeric(y)
  error('Adytum:InvalidArgument', 'pskdemod: input must be numeric');
end
lg = log2(M);
ispow2 = abs(lg - round(lg)) < 1e-12;
if strcmp(order, 'gray') && ~ispow2
  error('Adytum:InvalidArgument', 'pskdemod: gray order requires M to be a power of two');
end
if strcmp(outputtype, 'bit') && ~ispow2
  error('Adytum:InvalidArgument', 'pskdemod: bit output requires M to be a power of two');
end
yv = y(:);
idx = zeros(numel(yv), 1);
for n = 1:numel(yv)
  ph = mod(angle(yv(n)) - phase, 2 * pi);
  r = mod(round(ph * M / (2 * pi)), M);
  if strcmp(order, 'gray')
    sfound = 0;
    for s = 0:M-1
      if bitxor(s, floor(s / 2)) == r
        sfound = s;
        break;
      end
    end
    idx(n) = sfound;
  else
    idx(n) = r;
  end
end
if strcmp(outputtype, 'bit')
  k = round(lg);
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

function B = imhistmatch(A, ref, nbins)
% IMHISTMATCH  Match the histogram of image A to reference image ref.
% B = IMHISTMATCH(A,REF) maps each pixel of A through its empirical CDF
% rank in A to the corresponding quantile of REF (rank-based histogram
% matching), preserving the size and numeric class of A. Tied values in A
% share the CDF rank of the last tie. B = IMHISTMATCH(A,REF,NBINS) first
% quantizes the CDF rank into NBINS bins. Integer outputs are rounded and
% clamped to the class range.
if nargin < 2
  error('Adytum:InvalidArgument', 'imhistmatch: requires A and ref');
end
if (~isnumeric(A) && ~islogical(A)) || (~isnumeric(ref) && ~islogical(ref))
  error('Adytum:InvalidArgument', 'imhistmatch: A and ref must be numeric');
end
if isempty(A) || isempty(ref)
  error('Adytum:InvalidArgument', 'imhistmatch: A and ref must be nonempty');
end
nb = 0;
if nargin >= 3
  if ~isnumeric(nbins) || numel(nbins) ~= 1 || ~isfinite(nbins) || floor(nbins) ~= nbins || nbins < 1
    error('Adytum:InvalidArgument', 'imhistmatch: nbins must be a positive integer');
  end
  nb = double(nbins);
end
va = double(A(:));
vr = double(ref(:));
if any(~isfinite(va)) || any(~isfinite(vr))
  error('Adytum:InvalidArgument', 'imhistmatch: inputs must be finite');
end
nA = numel(va);
nR = numel(vr);
[sa, ia] = sort(va);
sr = sort(vr);
mapped = zeros(nA, 1);
k = 1;
while k <= nA
  e = k;
  while e < nA && sa(e + 1) == sa(k)
    e = e + 1;
  end
  q = e / nA;
  if nb > 0
    q = (ceil(q * nb) - 0.5) / nb;
  end
  idxr = ceil(q * nR);
  if idxr < 1
    idxr = 1;
  end
  if idxr > nR
    idxr = nR;
  end
  val = sr(idxr);
  for t = k:e
    mapped(t) = val;
  end
  k = e + 1;
end
out = zeros(nA, 1);
for k = 1:nA
  out(ia(k)) = mapped(k);
end
out = reshape(out, size(A));
cls = class(A);
if strcmp(cls, 'double')
  B = out;
elseif strcmp(cls, 'single')
  B = single(out);
elseif strcmp(cls, 'uint8')
  B = uint8(min(max(round(out), 0), 255));
elseif strcmp(cls, 'uint16')
  B = uint16(min(max(round(out), 0), 65535));
elseif strcmp(cls, 'int16')
  B = int16(min(max(round(out), -32768), 32767));
elseif strcmp(cls, 'int32')
  B = int32(min(max(round(out), -2147483648), 2147483647));
elseif strcmp(cls, 'int8')
  B = int8(min(max(round(out), -128), 127));
else
  B = out;
end
end

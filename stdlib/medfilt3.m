function B = medfilt3(A, sz)
% MEDFILT3  3-D median filter.
% B = MEDFILT3(A) filters the 3-D array A with a 3-by-3-by-3 median
% window; B = MEDFILT3(A,SZ) uses window SZ = [m n p] (odd positive
% integers; a scalar expands to [m m m]). Windows near the volume border
% use the in-bounds subset (truncated window, matching medfilt2). A 2-D
% input is treated as a single slice. The result is double with the same
% size as A.
if nargin < 2 || isempty(sz)
  sz = [3 3 3];
end
if ~isnumeric(sz) || ~isreal(sz)
  error('Adytum:InvalidArgument', 'medfilt3: window size must be numeric');
end
if numel(sz) == 1
  sz = [sz sz sz];
elseif numel(sz) == 2
  sz = [sz(1) sz(2) 1];
elseif numel(sz) ~= 3
  error('Adytum:InvalidArgument', 'medfilt3: window size must be a scalar or 2/3-element vector');
end
for d = 1:3
  if sz(d) < 1 || floor(sz(d)) ~= sz(d) || mod(sz(d), 2) ~= 1
    error('Adytum:InvalidArgument', 'medfilt3: window dimensions must be positive odd integers');
  end
end
if ~isnumeric(A) && ~islogical(A)
  error('Adytum:InvalidArgument', 'medfilt3: input must be numeric or logical');
end
sa = size(A);
if numel(sa) < 3
  sa(3) = 1;
end
if numel(sa) > 3
  error('Adytum:InvalidArgument', 'medfilt3: input must be 2-D or 3-D');
end
A3 = reshape(double(A), sa(1), sa(2), sa(3));
B = zeros(sa(1), sa(2), sa(3));
hm = floor(sz(1) / 2);
hn = floor(sz(2) / 2);
hp = floor(sz(3) / 2);
for i = 1:sa(1)
  i1 = max(1, i - hm);
  i2 = min(sa(1), i + hm);
  for j = 1:sa(2)
    j1 = max(1, j - hn);
    j2 = min(sa(2), j + hn);
    for k = 1:sa(3)
      k1 = max(1, k - hp);
      k2 = min(sa(3), k + hp);
      block = A3(i1:i2, j1:j2, k1:k2);
      B(i, j, k) = median(block(:));
    end
  end
end
B = reshape(B, size(A));
end

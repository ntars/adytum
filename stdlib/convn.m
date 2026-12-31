function C = convn(A, B, shape)
% CONVN  N-dimensional convolution (full, same, or valid).
% C = convn(A,B) returns the full N-D convolution of arrays A and B.
% C = convn(A,B,'same') returns the central part with the size of A, and
% C = convn(A,B,'valid') returns only the region of complete overlap.
if nargin < 3 || isempty(shape)
  shape = 'full';
end
key = lower(char(shape));
if isvector(A) && isvector(B)
  c = conv(A(:), B(:));
  la = numel(A);
  lb = numel(B);
  if strcmp(key, 'full')
    out = c;
  elseif strcmp(key, 'same')
    r0 = floor(lb / 2);
    out = c(r0 + 1:r0 + la);
  elseif strcmp(key, 'valid')
    if la < lb
      out = [];
    else
      out = c(lb:la);
    end
  else
    error('Adytum:InvalidArgument', 'convn: unknown shape');
  end
  if iscolumn(A) && iscolumn(B)
    C = out(:);
  else
    C = out(:).';
  end
  return;
end
sa = size(A);
sb = size(B);
if numel(sa) <= 2 && numel(sb) <= 2
  C = conv2(A, B, key);
  return;
end
if numel(sa) < 3
  sa(3) = 1;
end
if numel(sb) < 3
  sb(3) = 1;
end
if numel(sa) > 3 || numel(sb) > 3
  error('Adytum:InvalidArgument', 'convn: only 1-D, 2-D, and 3-D arrays are supported');
end
ma = sa(1); na = sa(2); pa = sa(3);
mb = sb(1); nb = sb(2); pb = sb(3);
A3 = reshape(A, ma, na, pa);
B3 = reshape(B, mb, nb, pb);
F = zeros(ma + mb - 1, na + nb - 1, pa + pb - 1);
for i = 1:ma
  for j = 1:na
    for k = 1:pa
      av = A3(i, j, k);
      if av == 0
        continue;
      end
      for l = 1:mb
        for m = 1:nb
          for n = 1:pb
            F(i + l - 1, j + m - 1, k + n - 1) = ...
              F(i + l - 1, j + m - 1, k + n - 1) + av * B3(l, m, n);
          end
        end
      end
    end
  end
end
if strcmp(key, 'full')
  C = F;
elseif strcmp(key, 'same')
  r0 = floor(mb / 2);
  c0 = floor(nb / 2);
  p0 = floor(pb / 2);
  C = F(r0 + 1:r0 + ma, c0 + 1:c0 + na, p0 + 1:p0 + pa);
elseif strcmp(key, 'valid')
  if ma < mb || na < nb || pa < pb
    C = [];
  else
    C = F(mb:ma, nb:na, pb:pa);
  end
else
  error('Adytum:InvalidArgument', 'convn: unknown shape');
end
end

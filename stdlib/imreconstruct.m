function J = imreconstruct(marker, mask, conn)
% IMARECONSTRUCT  Morphological reconstruction by geodesic dilation.
% J = imreconstruct(marker,mask) repeatedly dilates marker by an
% 8-connected (default) structuring element and clips the result to mask
% until convergence. Use conn = 4 for 4-connectivity. Every marker value
% must be less than or equal to the corresponding mask value.
if nargin < 2
  error('Adytum:InvalidArgument', 'imreconstruct: requires marker and mask');
end
if nargin < 3 || isempty(conn)
  conn = 8;
end
if ~isequal(size(marker), size(mask))
  error('Adytum:InvalidArgument', 'imreconstruct: marker and mask must have the same size');
end
if ~isscalar(conn) || (conn ~= 4 && conn ~= 8)
  error('Adytum:InvalidArgument', 'imreconstruct: conn must be 4 or 8');
end
M = double(marker);
K = double(mask);
if any(M(:) > K(:))
  error('Adytum:InvalidArgument', 'imreconstruct: marker must not exceed mask');
end
islog = islogical(marker) && islogical(mask);
[m, n] = size(M);
if conn == 4
  di = [-1 1 0 0];
  dj = [0 0 -1 1];
else
  di = [-1 -1 -1 0 0 1 1 1];
  dj = [-1 0 1 -1 1 -1 0 1];
end
J = M;
while true
  changed = false;
  newJ = J;
  for i = 1:m
    for j = 1:n
      v = J(i, j);
      for t = 1:numel(di)
        ii = i + di(t);
        jj = j + dj(t);
        if ii >= 1 && ii <= m && jj >= 1 && jj <= n
          if J(ii, jj) > v
            v = J(ii, jj);
          end
        end
      end
      if v > K(i, j)
        v = K(i, j);
      end
      if v ~= J(i, j)
        newJ(i, j) = v;
        changed = true;
      end
    end
  end
  J = newJ;
  if ~changed
    break;
  end
end
if islog
  J = J > 0;
end
end

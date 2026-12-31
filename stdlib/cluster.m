function T = cluster(Z, varargin)
% CLUSTER  Construct clusters from a hierarchical cluster tree.
% T = cluster(Z,'cutoff',c) cuts the tree at linkage distance c
% (merges with distance <= c are kept). T = cluster(Z,'maxclust',k)
% cuts the tree so that at most k clusters remain. The optional
% 'criterion','distance' pair is accepted for MATLAB compatibility.
n = size(Z, 1) + 1;
if n == 1
  T = 1;
  return;
end
cutoff = Inf;
maxclust = n;
have_max = false;
i = 1;
while i <= numel(varargin)
  a = varargin{i};
  if ischar(a) || (exist('isstring') && isstring(a))
    name = lower(char(a));
    if i + 1 > numel(varargin)
      error('Adytum:InvalidArgument', 'cluster: missing value for option');
    end
    if strcmp(name, 'cutoff')
      cutoff = varargin{i + 1};
    elseif strcmp(name, 'maxclust')
      maxclust = varargin{i + 1};
      have_max = true;
    elseif strcmp(name, 'criterion')
      crit = lower(char(varargin{i + 1}));
      if ~strcmp(crit, 'distance')
        error('Adytum:InvalidArgument', 'cluster: only the distance criterion is supported');
      end
    else
      error('Adytum:InvalidArgument', 'cluster: unknown option');
    end
    i = i + 2;
  else
    cutoff = a;
    i = i + 1;
  end
end
parent = 1:(2 * n - 1);
if have_max
  k = max(1, min(n, round(maxclust)));
  nmerge = n - k;
else
  nmerge = size(Z, 1);
end
for row = 1:size(Z, 1)
  if have_max
    if row > nmerge
      break;
    end
  elseif Z(row, 3) > cutoff
    continue;
  end
  a = Z(row, 1);
  b = Z(row, 2);
  par = n + row;
  parent(a) = par;
  parent(b) = par;
  parent(par) = par;
end
seen = zeros(0, 1);
T = zeros(n, 1);
next = 0;
for x = 1:n
  r = x;
  while parent(r) ~= r
    r = parent(r);
  end
  idx = find(seen == r);
  if isempty(idx)
    next = next + 1;
    seen(end + 1, 1) = r;
    T(x) = next;
  else
    T(x) = idx(1);
  end
end
end

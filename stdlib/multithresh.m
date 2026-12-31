function T = multithresh(A, N)
% MULTITHRESH  Multi-level Otsu thresholding.
% T = MULTITHRESH(A,N) partitions the values of A into N+1 classes by
% choosing N thresholds that maximize the between-class variance (the
% N-level Otsu criterion). Thresholds lie between adjacent distinct values
% (their midpoints), are returned in data units as a 1-by-N row vector,
% and are sorted ascending. N defaults to 1. NaN/Inf values are ignored.
if nargin < 2
  N = 1;
end
if ~isnumeric(N) || numel(N) ~= 1 || ~isfinite(N) || floor(N) ~= N || N < 1
  error('Adytum:InvalidArgument', 'multithresh: N must be a positive integer');
end
N = double(N);
if ~isnumeric(A)
  error('Adytum:InvalidArgument', 'multithresh: A must be numeric');
end
v = double(A(:));
v = v(isfinite(v));
if isempty(v)
  error('Adytum:InvalidArgument', 'multithresh: A has no finite values');
end
sv = sort(v);
K = 1;
u = zeros(1, numel(sv));
w = zeros(1, numel(sv));
u(1) = sv(1);
w(1) = 1;
for i = 2:numel(sv)
  if sv(i) == u(K)
    w(K) = w(K) + 1;
  else
    K = K + 1;
    u(K) = sv(i);
    w(K) = 1;
  end
end
u = u(1:K);
w = w(1:K);
if N >= K
  error('Adytum:InvalidArgument', 'multithresh: N must be smaller than the number of distinct values');
end
Pw = zeros(1, K + 1);
Ps = zeros(1, K + 1);
for k = 1:K
  Pw(k + 1) = Pw(k) + w(k);
  Ps(k + 1) = Ps(k) + w(k) * u(k);
end
C = N + 1;
dp = -Inf(C, K);
prev = zeros(C, K);
for j = 1:K
  dp(1, j) = Ps(j + 1)^2 / Pw(j + 1);
end
for c = 2:C
  for j = c:K
    best = -Inf;
    bi = c;
    for i = c:j
      wg = Pw(j + 1) - Pw(i);
      sg = Ps(j + 1) - Ps(i);
      cand = dp(c - 1, i - 1) + sg^2 / wg;
      if cand > best
        best = cand;
        bi = i;
      end
    end
    dp(c, j) = best;
    prev(c, j) = bi;
  end
end
cuts = zeros(1, N);
j = K;
for c = C:-1:2
  i = prev(c, j);
  cuts(c - 1) = i;
  j = i - 1;
end
T = zeros(1, N);
for g = 1:N
  i = cuts(g);
  T(g) = (u(i - 1) + u(i)) / 2;
end
end

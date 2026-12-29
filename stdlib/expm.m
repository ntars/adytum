function E = expm(A)
% EXPM  Matrix exponential via scaling and squaring (Taylor series).
[m, n] = size(A);
if m ~= n
  error('Adytum:InvalidArgument', 'expm: matrix must be square');
end
nrm = max(sum(abs(A), 2));
s = 0;
if nrm > 0.5
  s = ceil(log2(nrm / 0.5));
end
As = A / 2^s;
E = eye(m);
term = eye(m);
for k = 1:20
  term = term * As / k;
  E = E + term;
end
for k = 1:s
  E = E * E;
end
end

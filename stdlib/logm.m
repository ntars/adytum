function L = logm(A)
% LOGM  Matrix logarithm via repeated square roots and a power series.
n = size(A, 1);
if n ~= size(A, 2)
  error('Adytum:InvalidArgument', 'logm: matrix must be square');
end
B = A;
s = 0;
for k = 1:40
  if max(max(abs(B - eye(n)))) < 0.25
    break;
  end
  B = sqrtm(B);
  s = s + 1;
end
X = B - eye(n);
T = X;
L = zeros(n);
for k = 1:80
  L = L + ((-1)^(k + 1)) * T / k;
  T = T * X;
  if max(max(abs(T))) < 1e-16
    break;
  end
end
L = L * 2^s;
end

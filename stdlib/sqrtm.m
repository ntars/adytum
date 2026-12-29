function X = sqrtm(A)
% SQRTM  Matrix square root via the Denman-Beavers iteration.
n = size(A, 1);
if n ~= size(A, 2)
  error('Adytum:InvalidArgument', 'sqrtm: matrix must be square');
end
Y = A;
Z = eye(n);
for k = 1:60
  Yn = (Y + inv(Z)) / 2;
  Zn = (Z + inv(Y)) / 2;
  d = max(max(abs(Yn - Y)));
  Y = Yn;
  Z = Zn;
  if d < 1e-13
    break;
  end
end
X = Y;
end

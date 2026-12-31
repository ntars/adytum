function X = dlyap(A, B, C)
% DLYAP  Solve discrete-time Lyapunov equations.
% X = dlyap(A,Q) solves A*X*A' - X + Q = 0.
% X = dlyap(A,B,C) solves A*X*B' - X + C = 0.
% The equations are solved as linear systems via the Kronecker product
% vectorization.
if nargin < 2
  error('Adytum:InvalidArgument', 'dlyap: requires at least two inputs');
end
if nargin == 2
  Q = B;
  n = size(A, 1);
  if size(A, 2) ~= n || size(Q, 1) ~= n || size(Q, 2) ~= n
    error('Adytum:InvalidArgument', 'dlyap: A and Q must be square of equal size');
  end
  K = zeros(n * n, n * n);
  for i = 1:n
    for j = 1:n
      row = i + (j - 1) * n;
      for k = 1:n
        for l = 1:n
          col = k + (l - 1) * n;
          K(row, col) = A(i, k) * A(j, l);
        end
      end
    end
  end
  K = K - eye(n * n);
  rhs = -Q(:);
  x = K \ rhs;
  X = reshape(x, n, n);
  X = (X + X') / 2;
elseif nargin == 3
  n = size(A, 1);
  if size(A, 2) ~= n || size(B, 1) ~= n || size(B, 2) ~= n || size(C, 1) ~= n || size(C, 2) ~= n
    error('Adytum:InvalidArgument', 'dlyap: A, B, C must be square of equal size');
  end
  K = zeros(n * n, n * n);
  for i = 1:n
    for j = 1:n
      row = i + (j - 1) * n;
      for k = 1:n
        for l = 1:n
          col = k + (l - 1) * n;
          K(row, col) = A(i, k) * B(j, l);
        end
      end
    end
  end
  K = K - eye(n * n);
  x = K \ (-C(:));
  X = reshape(x, n, n);
else
  error('Adytum:InvalidArgument', 'dlyap: too many inputs');
end
end

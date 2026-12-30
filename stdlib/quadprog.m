function [x, fval] = quadprog(H, f, A, b)
% QUADPROG  Minimise 0.5*x'*H*x + f'*x subject to A*x <= b (penalty/Newton).
n = numel(f);
f = f(:);
x = zeros(n, 1);
rho = 10;
for outer = 1:10
  for iter = 1:200
    g = H * x + f;
    Hh = H;
    if nargin >= 4 && ~isempty(A)
      viol = A * x - b(:);
      active = viol > 0;
      if any(active)
        Aa = A(active, :);
        g = g + 2 * rho * Aa' * viol(active);
        Hh = H + 2 * rho * (Aa' * Aa);
      end
    end
    dx = -Hh \ g;
    x = x + dx;
    if norm(dx) < 1e-12
      break;
    end
  end
  rho = rho * 10;
end
fval = 0.5 * x' * H * x + f' * x;
end

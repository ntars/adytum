function [x, resnorm] = lsqnonneg(A, b)
% LSQNONNEG  Nonnegative least squares: min ||A*x - b|| subject to x >= 0.
%   Uses cyclic coordinate descent with projection; converges for the
%   small least-squares problems seen in practice.
    b = b(:);
    [m, n] = size(A);
    x = zeros(n, 1);
    for iter = 1:5000
        moved = 0;
        for j = 1:n
            a = A(:, j);
            denom = a' * a;
            if denom <= 0
                continue;
            end
            r = b - A * x;
            xj = x(j) + (a' * r) / denom;
            if xj < 0
                xj = 0;
            end
            if xj ~= x(j)
                x(j) = xj;
                moved = 1;
            end
        end
        if ~moved
            break;
        end
    end
    resnorm = sum((A * x - b).^2);
end

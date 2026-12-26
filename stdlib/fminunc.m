function [x, fval] = fminunc(fun, x0)
% FMINUNC  Unconstrained minimization of fun(x) from x0.
%   Gradient descent with finite-difference gradients and backtracking
%   line search; a lightweight alternative when no toolbox is present.
    x = x0(:)';
    n = numel(x);
    fval = fun(x);
    h = 1e-6;
    for iter = 1:2000
        g = zeros(size(x));
        for j = 1:n
            xp = x; xp(j) = xp(j) + h;
            xm = x; xm(j) = xm(j) - h;
            g(j) = (fun(xp) - fun(xm)) / (2 * h);
        end
        gn = sqrt(sum(g.^2));
        if gn < 1e-10
            break;
        end
        d = -g / gn;
        t = 1.0;
        improved = false;
        for ls = 1:60
            xt = x + t * d;
            ft = fun(xt);
            if ft < fval
                x = xt;
                fval = ft;
                improved = true;
                break;
            end
            t = t / 2;
        end
        if ~improved
            break;
        end
    end
end

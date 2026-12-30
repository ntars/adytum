function [x, fval, exitflag, output] = quadprog(H, f, A, b, Aeq, beq, lb, ub, x0, options)
% QUADPROG  Quadratic programming: min 0.5*x'*H*x + f'*x
%   subject to A*x <= b, Aeq*x = beq, lb <= x <= ub.
%   [x,fval,exitflag,output] = quadprog(H,f,A,b,Aeq,beq,lb,ub,x0,options)
%   uses a primal active-set method. exitflag: 1 optimal, -2 infeasible,
%   -6 H not positive definite.
    if nargin < 2
        error('Adytum:InvalidArgument', 'quadprog: expected (H, f, ...)');
    end
    if nargin < 3, A = []; end
    if nargin < 4, b = []; end
    if nargin < 5, Aeq = []; end
    if nargin < 6, beq = []; end
    if nargin < 7, lb = []; end
    if nargin < 8, ub = []; end
    if nargin < 9, x0 = []; end
    if nargin < 10 || isempty(options), options = optimset(); end
    f = f(:);
    n = numel(f);
    H = (H + H') / 2;
    output = struct('iterations', 0, 'algorithm', 'active-set');
    x = [];
    fval = [];
    exitflag = 0;
    ev = eig(H);
    if isempty(ev) || min(ev) <= 0
        exitflag = -6;
        warning('Adytum:InvalidProperty', 'quadprog: H must be symmetric positive definite');
        return;
    end
    % Assemble all constraints as G*x <= h with equality flags.
    G = []; h = []; isEq = [];
    if ~isempty(A)
        A = A;
        G = [G; A];
        h = [h; b(:)];
        isEq = [isEq; zeros(size(A, 1), 1)];
    end
    if ~isempty(Aeq)
        G = [G; Aeq; -Aeq];
        h = [h; beq(:); -beq(:)];
        isEq = [isEq; ones(2 * size(Aeq, 1), 1)];
    end
    if ~isempty(lb)
        for i = 1:n
            if isfinite(lb(i))
                row = zeros(1, n); row(i) = -1;
                G = [G; row];
                h = [h; -lb(i)];
                isEq = [isEq; 0];
            end
        end
    end
    if ~isempty(ub)
        for i = 1:n
            if isfinite(ub(i))
                row = zeros(1, n); row(i) = 1;
                G = [G; row];
                h = [h; ub(i)];
                isEq = [isEq; 0];
            end
        end
    end
    % Initial point.
    if isempty(x0)
        x = -H \ f;
    else
        x = x0(:);
    end
    x = x(:);
    if ~feasible_qp(G, h, isEq, x)
        xl = linprog(zeros(n, 1), A, b, Aeq, beq, lb, ub);
        if isempty(xl) || ~feasible_qp(G, h, isEq, xl)
            exitflag = -2;
            output.iterations = 0;
            if ~isempty(x0), x = x0(:); else x = nan(n, 1); end
            fval = 0.5 * x' * H * x + f' * x;
            return;
        end
        x = xl(:);
    end
    % Active set W: all equalities + near-active inequalities.
    W = [];
    for i = 1:size(G, 1)
        gi = G(i, :)';
        slack = h(i) - gi' * x;
        if isEq(i) || slack <= 1e-8
            W = [W; i];
        end
    end
    maxit = 50;
    if isfield(options, 'MaxIter') && ~isempty(options.MaxIter)
        maxit = min(200, options.MaxIter);
    end
    it = 0;
    for iter = 1:maxit
        it = iter;
        k = numel(W);
        if k > 0
            GW = G(W, :);
            M = [H, GW'; GW, zeros(k, k)];
            rhs = [-(H * x + f); h(W) - GW * x];
            sol = solve_reg(M, rhs, n);
            p = reshape(sol(1:n), n, 1);
            lam = reshape(sol(n + 1:end), k, 1);
        else
            GW = zeros(0, n);
            p = -(H \ (H * x + f));
            p = p(:);
            lam = zeros(0, 1);
        end
        if norm(p) <= 1e-10
            % Check multipliers for inequality rows in W.
            remove = 0;
            minlam = 0;
            minpos = 0;
            for q = 1:k
                wi = W(q);
                if ~isEq(wi)
                    lq = lam(q);
                    if lq < minlam - 1e-12
                        minlam = lq;
                        minpos = q;
                        remove = 1;
                    end
                end
            end
            if remove && minlam < -1e-8
                W(minpos) = [];
                continue;
            end
            exitflag = 1;
            break;
        end
        % Ratio test for blocking constraints not in W.
        alpha = 1;
        block = 0;
        for i = 1:size(G, 1)
            inW = any(W == i);
            if inW
                continue;
            end
            gp = G(i, :) * p;
            if gp > 1e-12
                ratio = (h(i) - G(i, :) * x) / gp;
                if ratio < alpha
                    alpha = ratio;
                    block = i;
                end
            end
        end
        if alpha < 0
            alpha = 0;
        end
        x = x + alpha * p;
        if block > 0 && alpha < 1
            W = [W; block];
        end
    end
    output.iterations = it;
    fval = 0.5 * x' * H * x + f' * x;
end

function tf = feasible_qp(G, h, isEq, x)
    tf = 1;
    if isempty(G), return; end
    for i = 1:size(G, 1)
        slack = h(i) - G(i, :) * x;
        if isEq(i)
            if abs(slack) > 1e-6
                tf = 0; return;
            end
        else
            if slack < -1e-6
                tf = 0; return;
            end
        end
    end
end

function sol = solve_reg(M, rhs, n)
    try
        sol = M \ rhs;
        if any(isnan(sol))
            error('singular');
        end
    catch
        k = size(M, 1) - n;
        R = M + 1e-10 * eye(size(M, 1));
        sol = R \ rhs;
    end
    if any(isnan(sol))
        sol = M \ rhs;
    end
end

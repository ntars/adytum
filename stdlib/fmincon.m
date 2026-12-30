function [x, fval, exitflag, output] = fmincon(fun, x0, A, b, Aeq, beq, lb, ub, nonlcon, options)
% FMINCON  Constrained nonlinear minimisation (SQP).
%   [x,fval,exitflag,output] = fmincon(fun,x0,A,b,Aeq,beq,lb,ub,nonlcon,options)
%   minimises fun(x) subject to A*x<=b, Aeq*x=beq, lb<=x<=ub and the
%   nonlinear constraints [c,ceq] = nonlcon(x) (c<=0, ceq=0).
%   Uses SQP with central-difference gradients and a quadprog subproblem.
    if nargin < 1
        error('Adytum:InvalidArgument', 'fmincon: expected at least (fun, x0)');
    end
    if nargin < 2 || isempty(x0), x0 = zeros(1, 1); end
    if nargin < 3, A = []; end
    if nargin < 4, b = []; end
    if nargin < 5, Aeq = []; end
    if nargin < 6, beq = []; end
    if nargin < 7, lb = []; end
    if nargin < 8, ub = []; end
    if nargin < 9, nonlcon = []; end
    if nargin < 10 || isempty(options), options = optimset('MaxIter', 100); end
    x = x0(:);
    n = numel(x);
    if ~isfield(options, 'MaxIter') || isempty(options.MaxIter)
        maxit = 100;
    else
        maxit = options.MaxIter;
    end
    if isfield(options, 'TolX') && ~isempty(options.TolX), tolx = options.TolX; else tolx = 1e-8; end
    if isfield(options, 'TolFun') && ~isempty(options.TolFun), tolf = options.TolFun; else tolf = 1e-6; end
    B = eye(n);
    it = 0;
    exitflag = 0;
    funcCount = 1;
    fval = fun(x);
    for iter = 1:maxit
        it = iter;
        f0 = fun(x);
        g = grad_fun(fun, x);
        funcCount = funcCount + 2 * n;
        [c, ceq] = eval_nonlcon(nonlcon, x);
        if ~isempty(c)
            Jc = jac_nonlcon(nonlcon, x, numel(c));
            funcCount = funcCount + 2 * n * numel(c);
        else
            Jc = zeros(0, n);
        end
        if ~isempty(ceq)
            Jceq = jac_ceq(nonlcon, x, numel(ceq));
        else
            Jceq = zeros(0, n);
        end
        if ~isempty(A)
            Ai = [A];
            bi = b(:) - A * x;
        else
            Ai = zeros(0, n);
            bi = zeros(0, 1);
        end
        if ~isempty(c)
            Ai = [Ai; Jc];
            bi = [bi; -c(:)];
        end
        if ~isempty(Aeq)
            Ae = [Aeq];
            be = beq(:) - Aeq * x;
        else
            Ae = zeros(0, n);
            be = zeros(0, 1);
        end
        if ~isempty(ceq)
            Ae = [Ae; Jceq];
            be = [be; -ceq(:)];
        end
        if ~isempty(lb), lbp = lb(:) - x; else lbp = []; end
        if ~isempty(ub), ubp = ub(:) - x; else ubp = []; end
        opts2 = options;
        opts2.MaxIter = 50;
        [p, ~, qef] = quadprog(B, g, Ai, bi, Ae, be, lbp, ubp, zeros(n, 1), opts2);
        if isempty(p) || qef < 0
            p = -g;
        end
        p = p(:);
        % Merit line search.
        mu = 10 + norm(g);
        phi0 = f0 + mu * viol(x, A, b, Aeq, beq, lb, ub, nonlcon);
        alpha = 1;
        fn = f0;
        xn = x;
        for ls = 1:40
            xn = x + alpha * p;
            fn = fun(xn);
            funcCount = funcCount + 1;
            if fn + mu * viol(xn, A, b, Aeq, beq, lb, ub, nonlcon) <= phi0 - 1e-12
                break;
            end
            alpha = alpha * 0.5;
        end
        s = alpha * p;
        x = x + s;
        % BFGS update (gradient difference of objective; simple damped update)
        gn = grad_fun(fun, x);
        funcCount = funcCount + 2 * n;
        y = gn - g;
        sy = s' * y;
        if sy > 1e-10
            B = B - (B * s * s' * B) / (s' * B * s) + (y * y') / sy;
            B = (B + B') / 2;
        end
        if norm(s) <= tolx * max(1, norm(x)) || norm(p) <= tolx
            exitflag = 1;
            break;
        end
        fval = fn;
    end
    fval = fun(x);
    output = struct('iterations', it, 'funcCount', funcCount, ...
        'firstorderopt', norm(grad_fun(fun, x)), 'algorithm', 'sqp');
end

function [c, ceq] = eval_nonlcon(nonlcon, x)
    c = []; ceq = [];
    if isempty(nonlcon), return; end
    try
        [c, ceq] = nonlcon(x);
    catch
        c = nonlcon(x);
        ceq = [];
    end
    if ~isempty(c), c = c(:); end
    if ~isempty(ceq), ceq = ceq(:); end
end

function J = jac_ceq(nonlcon, x, m)
    n = numel(x);
    J = zeros(m, n);
    for i = 1:n
        h = 1e-6 * max(1, abs(x(i)));
        e = zeros(n, 1); e(i) = h;
        [cp, eqp] = eval_nonlcon(nonlcon, x + e);
        [cm, eqm] = eval_nonlcon(nonlcon, x - e);
        if isempty(eqp)
            J(:, i) = zeros(m, 1);
        else
            J(:, i) = (eqp(:) - eqm(:)) / (2 * h);
        end
    end
end

function J = jac_nonlcon(nonlcon, x, m)
    n = numel(x);
    J = zeros(m, n);
    for i = 1:n
        h = 1e-6 * max(1, abs(x(i)));
        e = zeros(n, 1); e(i) = h;
        cp = eval_nonlcon(nonlcon, x + e);
        cm = eval_nonlcon(nonlcon, x - e);
        if isempty(cp)
            J(:, i) = zeros(m, 1);
        else
            J(:, i) = (cp(:) - cm(:)) / (2 * h);
        end
    end
end

function v = first_out(nonlcon, x)
    [c, ceq] = eval_nonlcon(nonlcon, x);
    v = c;
end

function v = second_out(nonlcon, x)
    [c, ceq] = eval_nonlcon(nonlcon, x);
    v = ceq;
end

function g = grad_fun(fun, x)
    n = numel(x);
    g = zeros(n, 1);
    for i = 1:n
        h = 1e-6 * max(1, abs(x(i)));
        e = zeros(n, 1); e(i) = h;
        g(i) = (fun(x + e) - fun(x - e)) / (2 * h);
    end
end

function J = jac_fun(fun, x, m)
    n = numel(x);
    J = zeros(m, n);
    for i = 1:n
        h = 1e-6 * max(1, abs(x(i)));
        e = zeros(n, 1); e(i) = h;
        J(:, i) = (fun(x + e) - fun(x - e)) / (2 * h);
    end
end

function v = viol(x, A, b, Aeq, beq, lb, ub, nonlcon)
    v = 0;
    if ~isempty(A)
        v = v + sum(max(0, A * x - b(:)));
    end
    if ~isempty(Aeq)
        v = v + sum(abs(Aeq * x - beq(:)));
    end
    if ~isempty(lb)
        v = v + sum(max(0, lb(:) - x));
    end
    if ~isempty(ub)
        v = v + sum(max(0, x - ub(:)));
    end
    [c, ceq] = eval_nonlcon(nonlcon, x);
    if ~isempty(c), v = v + sum(max(0, c)); end
    if ~isempty(ceq), v = v + sum(abs(ceq)); end
end

function m = merit(f, x, A, b, Aeq, beq, lb, ub, nonlcon)
    m = f + viol(x, A, b, Aeq, beq, lb, ub, nonlcon);
end

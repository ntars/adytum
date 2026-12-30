function q = integral2(fun, a, b, c, d)
% INTEGRAL2  Adaptive 2-D quadrature over the rectangle [a,b] x [c,d].
%   q = integral2(fun, a, b, c, d) integrates fun(x, y) with an adaptive
%   Gauss-Kronrod (7,15) rule in x and an adaptive 10-point Gauss-Legendre
%   rule in y, absolute tolerance 1e-8. fun should accept a vector of y
%   values for a scalar x; non-vectorized handles fall back to scalar calls.
    if nargin < 5
        error('Adytum:InvalidArgument', 'integral2: expected (fun, a, b, c, d)');
    end
    if ~isa(fun, 'function_handle')
        error('Adytum:InvalidArgument', 'integral2: first argument must be a function handle');
    end
    sgn = 1;
    if b < a, t = a; a = b; b = t; sgn = -sgn; end
    if d < c, t = c; c = d; d = t; sgn = -sgn; end
    if b == a || d == c
        q = 0;
        return;
    end
    tol = 1e-8;
    q = sgn * gk15_panels(fun, a, b, c, d, tol);
end

function q = gk15_panels(fun, a, b, c, d, tol)
    xgk = [0.9914553711208126, 0.9491079123427585, 0.8648644233597691, ...
           0.7415311855993945, 0.5860872354676911, 0.4058451513773972, ...
           0.2077849550078985, 0.0];
    wgk = [0.02293532201052922, 0.06309209262997855, 0.1047900103222502, ...
           0.1406532597155259, 0.1690047266392679, 0.1903505780647854, ...
           0.2044329400752989, 0.2094821410847278];
    wg = [0.1294849661688697, 0.2797053914892766, 0.3818300505051189, ...
          0.4179591836734694];
    cap = 2000;
    st = zeros(cap, 5);
    top = 1;
    q = 0;
    [K, E] = gk_eval(fun, a, b, xgk, wgk, wg, c, d);
    st(1, :) = [a, b, K, E, b - a];
    while top > 0
        row = st(top, :);
        top = top - 1;
        l = row(1); r = row(2); K = row(3); E = row(4); len = row(5);
        if E <= tol * len / (b - a) || len < 1e-12 || top + 2 > cap
            q = q + K;
        else
            m = (l + r) / 2;
            [K1, E1] = gk_eval(fun, l, m, xgk, wgk, wg, c, d);
            [K2, E2] = gk_eval(fun, m, r, xgk, wgk, wg, c, d);
            top = top + 1;
            st(top, :) = [l, m, K1, E1, len / 2];
            top = top + 1;
            st(top, :) = [m, r, K2, E2, len / 2];
        end
    end
end

function [K, E] = gk_eval(fun, l, r, xgk, wgk, wg, c, d)
    mid = (l + r) / 2;
    half = (r - l) / 2;
    fv = zeros(1, 15);
    fv(1) = inner_gl10(fun, mid, c, d);
    for k = 1:7
        xk = half * xgk(k);
        fv(2 * k) = inner_gl10(fun, mid - xk, c, d);
        fv(2 * k + 1) = inner_gl10(fun, mid + xk, c, d);
    end
    K = wgk(8) * fv(1);
    for k = 1:7
        K = K + wgk(k) * (fv(2 * k) + fv(2 * k + 1));
    end
    G = 0;
    for k = 1:3
        G = G + wg(k) * (fv(4 * k) + fv(4 * k + 1));
    end
    G = G + wg(4) * fv(1);
    K = half * K;
    G = half * G;
    E = abs(K - G);
end

function val = inner_gl10(fun, x, c, d)
    xn = [0.1488743389816312, 0.4333953941292472, 0.6794095682990244, ...
          0.8650633666889845, 0.9739065285171717];
    wn = [0.2955242247147529, 0.2692667193099963, 0.2190863625159820, ...
          0.1494513491505806, 0.0666713443086881];
    x5 = [0.5384693101056831, 0.9061798459386640];
    w5 = [0.4786286704993665, 0.2369268850561891];
    tol = 1e-9;
    cap = 400;
    st = zeros(cap, 5);
    top = 1;
    val = 0;
    [I, E] = gl_adapt_eval(fun, x, c, d, xn, wn, x5, w5);
    st(1, :) = [c, d, I, E, d - c];
    while top > 0
        row = st(top, :);
        top = top - 1;
        l = row(1); r = row(2); I = row(3); E = row(4); len = row(5);
        if E <= tol * len / (d - c) || len < 1e-12 || top + 2 > cap
            val = val + I;
        else
            m = (l + r) / 2;
            [I1, E1] = gl_adapt_eval(fun, x, l, m, xn, wn, x5, w5);
            [I2, E2] = gl_adapt_eval(fun, x, m, r, xn, wn, x5, w5);
            top = top + 1;
            st(top, :) = [l, m, I1, E1, len / 2];
            top = top + 1;
            st(top, :) = [m, r, I2, E2, len / 2];
        end
    end
end

function [I, E] = gl_adapt_eval(fun, x, l, r, xn, wn, x5, w5)
    mid = (l + r) / 2;
    half = (r - l) / 2;
    ys10 = [xn, -xn];
    wts10 = [wn, wn];
    vals10 = eval_y(fun, x, mid + half * ys10);
    I = half * sum(wts10 .* vals10);
    ys5 = [x5, -x5, 0.0];
    wts5 = [w5, w5, 0.5688888888888889];
    vals5 = eval_y(fun, x, mid + half * ys5);
    I5 = half * sum(wts5 .* vals5);
    E = abs(I - I5) * 0.1;
end

function vals = eval_y(fun, x, ys)
    vals = zeros(size(ys));
    ok = false;
    try
        v = fun(x, ys);
        if numel(v) == numel(ys)
            vals = reshape(v, size(ys));
            ok = true;
        end
    catch
        ok = false;
    end
    if ~ok
        for i = 1:numel(ys)
            vals(i) = fun(x, ys(i));
        end
    end
end

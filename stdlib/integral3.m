function q = integral3(fun, xmin, xmax, ymin, ymax, zmin, zmax)
% INTEGRAL3  Adaptive 3-D quadrature over a box [xmin,xmax]x[ymin,ymax]x[zmin,zmax].
%   q = integral3(fun, xmin, xmax, ymin, ymax, zmin, zmax) integrates
%   fun(x, y, z). For each (x, y) the z integral uses a composite 10-point
%   Gauss-Legendre rule (8 panels); the y integral is adaptive 10-point
%   Gauss-Legendre and the outer x integral adaptive Gauss-Kronrod (7,15),
%   absolute tolerance 1e-8.
    if nargin < 7
        error('Adytum:InvalidArgument', 'integral3: expected (fun, xmin, xmax, ymin, ymax, zmin, zmax)');
    end
    if ~isa(fun, 'function_handle')
        error('Adytum:InvalidArgument', 'integral3: first argument must be a function handle');
    end
    sgn = 1;
    if xmax < xmin, t = xmin; xmin = xmax; xmax = t; sgn = -sgn; end
    if ymax < ymin, t = ymin; ymin = ymax; ymax = t; sgn = -sgn; end
    if zmax < zmin, t = zmin; zmin = zmax; zmax = t; sgn = -sgn; end
    if xmax == xmin || ymax == ymin || zmax == zmin
        q = 0;
        return;
    end
    tol = 1e-8;
    q = sgn * gk15_panels3(fun, xmin, xmax, ymin, ymax, zmin, zmax, tol);
end

function q = gk15_panels3(fun, a, b, c, d, z0, z1, tol)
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
    [K, E] = gk3_eval(fun, a, b, c, d, z0, z1, xgk, wgk, wg);
    st(1, :) = [a, b, K, E, b - a];
    while top > 0
        row = st(top, :);
        top = top - 1;
        l = row(1); r = row(2); K = row(3); E = row(4); len = row(5);
        if E <= tol * len / (b - a) || len < 1e-12 || top + 2 > cap
            q = q + K;
        else
            m = (l + r) / 2;
            [K1, E1] = gk3_eval(fun, l, m, c, d, z0, z1, xgk, wgk, wg);
            [K2, E2] = gk3_eval(fun, m, r, c, d, z0, z1, xgk, wgk, wg);
            top = top + 1;
            st(top, :) = [l, m, K1, E1, len / 2];
            top = top + 1;
            st(top, :) = [m, r, K2, E2, len / 2];
        end
    end
end

function [K, E] = gk3_eval(fun, l, r, c, d, z0, z1, xgk, wgk, wg)
    mid = (l + r) / 2;
    half = (r - l) / 2;
    fv = zeros(1, 15);
    fv(1) = inner_y(fun, mid, c, d, z0, z1);
    for k = 1:7
        xk = half * xgk(k);
        fv(2 * k) = inner_y(fun, mid - xk, c, d, z0, z1);
        fv(2 * k + 1) = inner_y(fun, mid + xk, c, d, z0, z1);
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

function val = inner_y(fun, x, c, d, z0, z1)
    xn = [0.1488743389816312, 0.4333953941292472, 0.6794095682990244, ...
          0.8650633666889845, 0.9739065285171717];
    wn = [0.2955242247147529, 0.2692667193099963, 0.2190863625159820, ...
          0.1494513491505806, 0.0666713443086881];
    x5 = [0.5384693101056831, 0.9061798459386640];
    w5 = [0.4786286704993665, 0.2369268850561891];
    tol = 1e-9;
    cap = 200;
    st = zeros(cap, 5);
    top = 1;
    val = 0;
    [I, E] = gl_y_eval(fun, x, c, d, z0, z1, xn, wn, x5, w5);
    st(1, :) = [c, d, I, E, d - c];
    while top > 0
        row = st(top, :);
        top = top - 1;
        l = row(1); r = row(2); I = row(3); E = row(4); len = row(5);
        if E <= tol * len / (d - c) || len < 1e-12 || top + 2 > cap
            val = val + I;
        else
            m = (l + r) / 2;
            [I1, E1] = gl_y_eval(fun, x, l, m, z0, z1, xn, wn, x5, w5);
            [I2, E2] = gl_y_eval(fun, x, m, r, z0, z1, xn, wn, x5, w5);
            top = top + 1;
            st(top, :) = [l, m, I1, E1, len / 2];
            top = top + 1;
            st(top, :) = [m, r, I2, E2, len / 2];
        end
    end
end

function [I, E] = gl_y_eval(fun, x, l, r, z0, z1, xn, wn, x5, w5)
    mid = (l + r) / 2;
    half = (r - l) / 2;
    ys10 = mid + half * [xn, -xn];
    w10 = [wn, wn];
    I = 0;
    for i = 1:numel(ys10)
        I = I + w10(i) * inner_z(fun, x, ys10(i), z0, z1);
    end
    I = half * I;
    ys5 = mid + half * [x5, -x5, 0.0];
    w5f = [w5, w5, 0.5688888888888889];
    I5 = 0;
    for i = 1:numel(ys5)
        I5 = I5 + w5f(i) * inner_z(fun, x, ys5(i), z0, z1);
    end
    I5 = half * I5;
    E = abs(I - I5) * 0.1;
end

function v = inner_z(fun, x, y, a, b)
    xn = [0.1488743389816312, 0.4333953941292472, 0.6794095682990244, ...
          0.8650633666889845, 0.9739065285171717];
    wn = [0.2955242247147529, 0.2692667193099963, 0.2190863625159820, ...
          0.1494513491505806, 0.0666713443086881];
    panels = 8;
    h = (b - a) / panels;
    zs = zeros(1, panels * 10);
    wz = zeros(1, panels * 10);
    for p = 0:panels - 1
        l = a + p * h;
        r = l + h;
        pm = (l + r) / 2;
        ph = (r - l) / 2;
        base = p * 10;
        zs(base + 1:base + 5) = pm + ph * xn;
        zs(base + 6:base + 10) = pm - ph * xn;
        wz(base + 1:base + 5) = ph * wn;
        wz(base + 6:base + 10) = ph * wn;
    end
    vals = eval_z(fun, x, y, zs);
    v = sum(wz .* vals);
end


function fz = eval_z(fun, x, y, zs)
    fz = zeros(size(zs));
    ok = false;
    try
        v = fun(x, y, zs);
        if numel(v) == numel(zs)
            fz = reshape(v, size(zs));
            ok = true;
        end
    catch
        ok = false;
    end
    if ~ok
        for i = 1:numel(zs)
            fz(i) = fun(x, y, zs(i));
        end
    end
end

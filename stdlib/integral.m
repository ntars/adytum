function q = integral(f, a, b)
% INTEGRAL  Adaptive composite Simpson quadrature of f on [a, b].
%   q = integral(f, a, b) integrates the function handle f over [a, b]
%   using an iterative adaptive Simpson rule with absolute tolerance 1e-10.
    if b < a
        q = -integral(f, b, a);
        return;
    end
    if b == a
        q = 0;
        return;
    end
    tol = 1e-10;
    fa = f(a); fb = f(b); m = (a + b) / 2; fm = f(m);
    S = (b - a) / 6 * (fa + 4*fm + fb);
    cap = 100000;
    stack = zeros(cap, 7);
    top = 1;
    stack(1, :) = [a, b, fa, fm, fb, S, b - a];
    q = 0;
    while top > 0
        row = stack(top, :);
        top = top - 1;
        a1 = row(1); b1 = row(2); fa1 = row(3); fm1 = row(4); fb1 = row(5);
        S1 = row(6); len = row(7);
        m1 = (a1 + b1) / 2;
        lm = (a1 + m1) / 2;
        rm = (m1 + b1) / 2;
        flm = f(lm); frm = f(rm);
        SL = (m1 - a1) / 6 * (fa1 + 4*flm + fm1);
        SR = (b1 - m1) / 6 * (fm1 + 4*frm + fb1);
        if abs(SL + SR - S1) < 15 * tol * len / (b - a) || len < 1e-13
            q = q + SL + SR;
        elseif top + 2 > cap
            q = q + SL + SR;
        else
            top = top + 1;
            stack(top, :) = [a1, m1, fa1, flm, fm1, SL, len / 2];
            top = top + 1;
            stack(top, :) = [m1, b1, fm1, frm, fb1, SR, len / 2];
        end
    end
end

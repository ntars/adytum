function [Ai, Aip, Bi, Bip] = airy(x)
% AIRY  Airy functions Ai, Ai', Bi, Bi' (power series / large-x asymptotic).
Ai = zeros(size(x)); Aip = zeros(size(x));
Bi = zeros(size(x)); Bip = zeros(size(x));
a0c = 0.355028053887817239;
a1c = -0.258819403792806798;
b0c = 0.614926627446000735;
b1c = 0.448288357353826358;
for k = 1:numel(x)
    xx = x(k);
    if abs(xx) <= 8
        N = 80;
        aA = zeros(N + 3, 1); bB = zeros(N + 3, 1);
        aA(1) = a0c; aA(2) = a1c; aA(3) = 0;
        bB(1) = b0c; bB(2) = b1c; bB(3) = 0;
        for m = 1:N
            aA(m + 3) = aA(m) / ((m + 2) * (m + 1));
            bB(m + 3) = bB(m) / ((m + 2) * (m + 1));
        end
        ai = 0; aip = 0; bi = 0; bip = 0;
        p = 1;
        for n = 0:N
            ai = ai + aA(n + 1) * p;
            aip = aip + n * aA(n + 1) * (p / max(abs(xx), 1)) * sign(xx);
            bi = bi + bB(n + 1) * p;
            bip = bip + n * bB(n + 1) * (p / max(abs(xx), 1)) * sign(xx);
            p = p * xx;
        end
        % exact derivative via separate series (avoid sign/power ambiguity)
        aip = 0; bip = 0; p = 1;
        for n = 0:N-1
            aip = aip + (n + 1) * aA(n + 2) * (xx^n);
            bip = bip + (n + 1) * bB(n + 2) * (xx^n);
        end
        Ai(k) = ai; Aip(k) = aip; Bi(k) = bi; Bip(k) = bip;
    elseif xx > 0
        z = (2 / 3) * xx^1.5;
        pref = 1 / (2 * sqrt(pi) * xx^0.25);
        Ai(k) = pref * exp(-z);
        Aip(k) = -Ai(k) * sqrt(xx);
        Bi(k) = 1 / (sqrt(pi) * xx^0.25) * exp(z);
        Bip(k) = Bi(k) * sqrt(xx);
    else
        Ai(k) = NaN; Aip(k) = NaN; Bi(k) = NaN; Bip(k) = NaN;
    end
end
end

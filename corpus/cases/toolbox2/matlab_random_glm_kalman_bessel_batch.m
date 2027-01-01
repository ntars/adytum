% random/glmfit/kalman/besself (analytic).
rng(42);
r1 = random('Uniform', 2, 5, 2, 3);
rng(42);
u1 = rand(2, 3);
ok1 = isequal(size(r1), [2 3]) && max(max(abs(r1 - (2 + 3 * u1)))) == 0;
rng(7);
r2 = random('Normal', 1, 2, 2, 2);
rng(7);
u2 = rand(2, 2);
ok2 = isequal(size(r2), [2 2]) && max(max(abs(r2 - norminv(u2, 1, 2)))) < 1e-12;
rng(9);
r3 = random('Exponential', 2, 3, 1);
rng(9);
u3 = rand(3, 1);
ok3 = isequal(size(r3), [3 1]) && max(abs(r3 - (-2 * log(1 - u3)))) < 1e-12;
rng(11);
r4 = random('Poisson', 3, 2, 3);
rng(11);
u4 = rand(2, 3);
d4 = makedist('Poisson', 3);
ok4 = isequal(size(r4), [2 3]) && max(max(abs(r4 - icdf(d4, u4)))) == 0 && all(r4(:) >= 0) && all(r4(:) == floor(r4(:)));
rng(13);
r5 = random('Binomial', 5, 0.5, [2 4]);
ok5 = isequal(size(r5), [2 4]) && all(r5(:) >= 0) && all(r5(:) <= 5) && all(r5(:) == floor(r5(:)));
pd = makedist('Beta', 2, 3);
rng(1);
r6 = random(pd, 2, 2);
rng(1);
u6 = rand(2, 2);
ok6 = isequal(size(r6), [2 2]) && max(max(abs(r6 - icdf(pd, u6)))) < 1e-12 && all(r6(:) >= 0) && all(r6(:) <= 1);
r7 = random('Normal', 0, 1);
ok7 = isequal(size(r7), [1 1]);
rng(5);
ra = random('norm', 0, 1, 1, 3);
rng(5);
rb = random('Normal', 0, 1, 1, 3);
ok8 = max(abs(ra - rb)) == 0;
ok9 = false;
try
  random('Bogus', 1);
catch
  ok9 = true;
end
ok10 = false;
try
  random('Normal', 0);
catch
  ok10 = true;
end
ok11 = false;
try
  random('Uniform', 1, 0, 2, 2);
catch
  ok11 = true;
end
ok12 = false;
try
  random('Normal', 0, 1, 0, 2);
catch
  ok12 = true;
end
ok13 = false;
try
  random('Normal', 0, 1, 1.5, 2);
catch
  ok13 = true;
end

t = (1:4)';
X = [ones(4, 1) t];
y = 2 + 3 * t;
[bn, devn, sn] = glmfit(X, y, 'normal');
ok14 = max(abs(bn - [2; 3])) < 1e-12 && abs(devn) < 1e-20 && sn.dfe == 2 && abs(sn.s) < 1e-12;
ok15 = max(abs(sn.fitted - y)) < 1e-12 && max(abs(sn.resid)) < 1e-12 && isfield(sn, 'covb') && isfield(sn, 'se');
yn = y + [0.1; -0.2; 0.1; 0];
[bn2, devn2, sn2] = glmfit(X, yn, 'normal');
bref = X \ yn;
ok16 = max(abs(bn2 - bref)) < 1e-12 && abs(devn2 - sum((yn - X * bn2) .^ 2)) < 1e-12;
se_ref = sqrt(diag(inv(X' * X))) * sqrt(devn2 / 2);
ok17 = max(abs(sn2.se - se_ref)) < 1e-10 && max(abs(sn2.t - bn2 ./ sn2.se)) < 1e-10;
p_ref = 2 * (1 - tcdf(abs(sn2.t), 2));
ok18 = max(abs(sn2.p - p_ref)) < 1e-10 && sn2.dfe == 2;
Xb = [1 0; 1 0; 1 0; 1 0; 1 1; 1 1; 1 1; 1 1];
kb = [1; 1; 1; 1; 3; 3; 3; 3];
[bb, devb, sb] = glmfit(Xb, kb, 'binomial', 'BinomialSize', 4);
ok19 = max(abs(bb - [-log(3); 2 * log(3)])) < 1e-9 && abs(devb) < 1e-9 && sb.dfe == 6;
Wb = diag(4 * 0.25 * 0.75 * ones(8, 1));
seb = sqrt(diag(inv(Xb' * Wb * Xb)));
ok20 = max(abs(sb.se - seb)) < 1e-9 && isfield(sb, 'covb') && max(abs(sb.fitted - [0.25; 0.25; 0.25; 0.25; 0.75; 0.75; 0.75; 0.75])) < 1e-9;
ymat = [kb, 4 * ones(8, 1)];
[bbm, devbm] = glmfit(Xb, ymat, 'binomial');
ok21 = max(abs(bbm - bb)) < 1e-9 && abs(devbm) < 1e-9;
Xc = [1 0; 1 0; 1 1; 1 1; 1 2; 1 2];
yb = [0.25; 0.25; 0.5; 0.5; 0.75; 0.75];
[bc, devc, sc] = glmfit(Xc, yb, 'binomial');
ok22 = max(abs(bc - [-log(3); log(3)])) < 1e-9 && abs(devc) < 1e-9 && sc.dfe == 4;
[bi, devi] = glmfit(ones(4, 1), [1; 0; 1; 0], 'binomial');
ok23 = abs(bi) < 1e-10 && abs(devi - 8 * log(2)) < 1e-9;
Xp = [1 0; 1 0; 1 1; 1 1];
yp = [2; 2; 6; 6];
[bp, devp, sp] = glmfit(Xp, yp, 'poisson');
ok24 = max(abs(bp - [log(2); log(3)])) < 1e-9 && abs(devp) < 1e-9 && sp.dfe == 2;
[bi2, devi2] = glmfit(ones(3, 1), [1; 2; 3], 'poisson');
ok25 = abs(bi2 - log(2)) < 1e-10 && abs(devi2 - 2 * (log(0.5) + 3 * log(1.5))) < 1e-9;
ok26 = false;
try
  glmfit(X, [1; 2; 3], 'normal');
catch
  ok26 = true;
end
ok27 = false;
try
  glmfit(X, y, 'bogus');
catch
  ok27 = true;
end
ok28 = false;
try
  glmfit(X, y, 'normal', 'Link', 'log');
catch
  ok28 = true;
end
ok29 = false;
try
  glmfit(X, y, 'poisson', 'Link', 'logit');
catch
  ok29 = true;
end
ok30 = false;
try
  glmfit(X, [2; 3; 4; 5], 'binomial');
catch
  ok30 = true;
end
ok31 = false;
try
  glmfit(Xp, [-1; 2; 3; 4], 'poisson');
catch
  ok31 = true;
end
ok32 = false;
try
  glmfit(X, y, 'normal', 'bogus', 1);
catch
  ok32 = true;
end

sys = ss(0, 1, 1, 0);
[kest, L, P] = kalman(sys, 1, 1);
ok33 = abs(P - 1) < 1e-10 && abs(L - 1) < 1e-10 && strcmp(kest.Type, 'ss');
ok34 = abs(kest.A + 1) < 1e-10 && max(abs(kest.B - [1 1])) < 1e-10 && max(abs(kest.C - [1; 1])) < 1e-10 && max(max(abs(kest.D))) == 0;
sys2 = ss([0 1; 0 0], [0; 1], [1 0], 0);
Q2 = eye(2);
[k2, L2, P2] = kalman(sys2, Q2, 1);
res = sys2.A * P2 + P2 * sys2.A' - P2 * sys2.C' * inv(1) * sys2.C * P2 + Q2;
ok35 = max(max(abs(res))) < 1e-10 && max(max(abs(P2 - P2'))) < 1e-10 && max(abs(L2 - P2 * sys2.C')) < 1e-10;
ev = eig(sys2.A - L2 * sys2.C);
ok36 = all(real(ev) < 0) && isequal(size(k2.C), [3 2]) && isequal(size(k2.D), [3 2]);
sd = ss(0.5, 1, 1, 0);
sd.Ts = 0.5;
[kd, Ld, Pd] = kalman(sd, 1, 1);
Pex = (0.25 + sqrt(4.0625)) / 2;
ok37 = abs(Pd - Pex) < 1e-9 && abs(Ld - 0.5 * Pex / (Pex + 1)) < 1e-9 && abs(kd.A - (0.5 - Ld)) < 1e-9;
[k3, L3, P3] = kalman(sys, 1, 1, 0.5);
ok38 = abs(P3 - 0.5) < 1e-10 && abs(L3 - 1) < 1e-10 && abs(k3.A + 1) < 1e-10 && max(abs(k3.B - [1 1])) < 1e-10;
% Cross-covariance scalar check: (P+N)^2 = Q*R with N=0.5 -> P=0.5, L=1.
sysm = ss(0, 1, [1; 1], zeros(2, 1));
[km, Lm, Pm] = kalman(sysm, 1, eye(2));
ok39 = abs(Pm - 1 / sqrt(2)) < 1e-9 && max(abs(Lm - [1 / sqrt(2), 1 / sqrt(2)])) < 1e-9 && isequal(size(km.C), [3 1]) && isequal(size(km.D), [3 3]);
ok40 = false;
try
  kalman(tf(1, [1 1]), 1, 1);
catch
  ok40 = true;
end
ok41 = false;
try
  kalman(sys, ones(2), 1);
catch
  ok41 = true;
end
ok42 = false;
try
  kalman(sys, 1, 0);
catch
  ok42 = true;
end
ok43 = false;
try
  kalman(sys, 1, 1, [1 2]);
catch
  ok43 = true;
end

[b1, a1] = besself(1, 2);
ok44 = max(abs(b1 - [0 2])) == 0 && max(abs(a1 - [1 2])) == 0;
w2 = 2;
H1 = polyval(b1, 1i * w2) / polyval(a1, 1i * w2);
ok45 = abs(abs(H1) - 1 / sqrt(2)) < 1e-12 && abs(polyval(b1, 0) / polyval(a1, 0) - 1) < 1e-12;
[b2, a2] = besself(2, 1);
ok46 = max(abs(b2 - [0 0 3])) == 0 && max(abs(a2 - [1 3 3])) == 0;
[b3, a3] = besself(3, 1);
ok47 = max(abs(b3 - [0 0 0 15])) == 0 && max(abs(a3 - [1 6 15 15])) == 0;
[b4, a4] = besself(4, 1);
ok48 = max(abs(b4 - [0 0 0 0 105])) == 0 && max(abs(a4 - [1 10 45 105 105])) == 0;
[b2w, a2w] = besself(2, 2);
ok49 = max(abs(b2w - [0 0 12])) == 0 && max(abs(a2w - [1 6 12])) == 0;
[bh, ah] = besself(2, 1, 'high');
ok50 = max(abs(bh - [1 0 0])) == 0 && max(abs(ah - [1 1 1 / 3])) < 1e-12;
ok51 = abs(polyval(bh, 0)) < 1e-12 && abs(polyval(bh, 1) / polyval(ah, 1) - 3 / 7) < 1e-12 && abs(bh(1) / ah(1) - 1) < 1e-12;
[bp, ap] = besself(1, [1 3]);
ok52 = max(abs(bp - [0 2 0])) < 1e-12 && max(abs(ap - [1 2 3])) < 1e-12;
[bs, as] = besself(1, [1 3], 'stop');
ok53 = max(abs(bs - [1 0 3])) < 1e-12 && max(abs(as - [1 2 3])) < 1e-12;
ok54 = false;
try
  besself(0, 1);
catch
  ok54 = true;
end
ok55 = false;
try
  besself(1.5, 1);
catch
  ok55 = true;
end
ok56 = false;
try
  besself(2, -1);
catch
  ok56 = true;
end
ok57 = false;
try
  besself(1, [3 1]);
catch
  ok57 = true;
end
ok58 = false;
try
  besself(1, [1 2 3]);
catch
  ok58 = true;
end
ok59 = false;
try
  besself(1, 1, 'bogus');
catch
  ok59 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ...
  ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ...
  ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46 ok47 ok48 ok49 ok50 ...
  ok51 ok52 ok53 ok54 ok55 ok56 ok57 ok58 ok59]);

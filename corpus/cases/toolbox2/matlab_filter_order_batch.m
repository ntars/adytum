% buttord, cheb1ord, cheb2ord, ellipord (analytic).
H = @(w, b, a) abs(sum(b .* exp(-1i * w * (0:numel(b)-1))) ./ sum(a .* exp(-1i * w * (0:numel(a)-1))));

[nb, Wb] = buttord(0.5, 0.8, 3, 20);
ok1 = nb == 3;
[b, a] = butter(nb, Wb);
ok2 = 20 * log10(H(pi * 0.5, b, a)) > -3 - 1e-9;
ok3 = 20 * log10(H(pi * 0.8, b, a)) <= -20 + 1e-9;
[b1, a1] = butter(nb - 1, Wb);
ok4 = 20 * log10(H(pi * 0.8, b1, a1)) > -20;

[nh, Wh] = buttord(0.8, 0.5, 3, 20);
ok5 = nh == 3 && abs(Wh - 2/pi * atan(tan(pi * 0.5 / 2) * (10^(20/10) - 1)^(1/(2 * nh)))) < 1e-12;
[b, a] = butter(nh, Wh, 'high');
ok6 = 20 * log10(H(pi * 0.8, b, a)) > -3 - 1e-9 && 20 * log10(H(pi * 0.5, b, a)) <= -20 + 1e-9;

[nbp, Wbp] = buttord([0.3 0.6], [0.2 0.75], 3, 20);
ok7 = nbp == 4 && isequal(size(Wbp), [1 2]);
[b, a] = butter(nbp, Wbp);
ok8 = 20 * log10(H(pi * 0.3, b, a)) > -3 - 1e-9 && 20 * log10(H(pi * 0.6, b, a)) > -3 - 1e-9;
ok9 = 20 * log10(H(pi * 0.2, b, a)) <= -20 + 1e-9 && 20 * log10(H(pi * 0.75, b, a)) <= -20 + 1e-9;

[nbs, Wbs] = buttord([0.2 0.8], [0.35 0.65], 3, 20);
ok10 = nbs == 3;
[b, a] = butter(nbs, Wbs, 'stop');
ok11 = 20 * log10(H(pi * 0.2, b, a)) > -3 - 1e-9 && 20 * log10(H(pi * 0.8, b, a)) > -3 - 1e-9;
ok12 = 20 * log10(H(pi * 0.35, b, a)) <= -20 + 1e-9 && 20 * log10(H(pi * 0.65, b, a)) <= -20 + 1e-9;

[na, Wa] = buttord(2, 4, 3, 20, 's');
naref = ceil(log10((10^(20/10) - 1) / (10^(3/10) - 1)) / (2 * log10(2)));
ok13 = na == naref && abs(Wa - 4 / (10^(20/10) - 1)^(1/(2 * na))) < 1e-12;

[nc1, Wc1] = cheb1ord(0.5, 0.8, 3, 20);
ok14 = nc1 == 2 && abs(Wc1 - 0.5) < 1e-12;
[b, a] = cheby1(nc1, 3, Wc1);
ok15 = abs(20 * log10(H(pi * 0.5, b, a)) + 3) < 1e-9 && 20 * log10(H(pi * 0.8, b, a)) <= -20 + 1e-9;

[nc2, Wc2] = cheb2ord(0.5, 0.8, 3, 20);
ok16 = nc2 == 2 && abs(Wc2 - 0.8) < 1e-12;
[b, a] = cheby2(nc2, 20, Wc2);
ok17 = 20 * log10(H(pi * 0.5, b, a)) > -3 - 1e-9 && abs(20 * log10(H(pi * 0.8, b, a)) + 20) < 1e-9;

[nch, Wch] = cheb1ord(0.8, 0.5, 3, 20);
ok18 = nch == 2 && abs(Wch - 0.8) < 1e-12;
[nb1, Wb1] = cheb1ord([0.3 0.6], [0.2 0.75], 3, 20);
ok19 = isequal(size(Wb1), [1 2]) && max(abs(Wb1 - [0.3 0.6])) < 1e-12 && nb1 >= 1;
[nb2, Wb2] = cheb2ord([0.3 0.6], [0.2 0.75], 3, 20);
ok20 = isequal(size(Wb2), [1 2]) && max(abs(Wb2 - [0.2 0.75])) < 1e-12 && nb2 >= 1;

[ne, We] = ellipord(0.5, 0.8, 3, 20);
k = 1 / (tan(pi * 0.4) / tan(pi * 0.25));
k1 = sqrt((10^(3/10) - 1) / (10^(20/10) - 1));
nref = ceil(ellipke(k^2) * ellipke(1 - k1^2) / (ellipke(k1^2) * ellipke(1 - k^2)));
ok21 = ne == nref && abs(We - 0.5) < 1e-12;
[ne2, We2] = ellipord(0.5, 0.8, 3, 40);
ok22 = ne2 > ne && abs(We2 - 0.5) < 1e-12;
[neb, Web] = ellipord([0.2 0.8], [0.35 0.65], 3, 20);
ok23 = isequal(size(Web), [1 2]) && max(abs(Web - [0.2 0.8])) < 1e-12 && neb >= 1;
ok24 = false;
try
  buttord(0.5, 0.8, 20, 3);
catch
  ok24 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24]);

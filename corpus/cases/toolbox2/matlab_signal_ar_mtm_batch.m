% pburg/pcov/pmtm (analytic).
x4 = [1 2 3 4];
[p1, f1] = pburg(x4, 1, 4, 1);
ok1 = isequal(size(p1), [3 1]) && isequal(size(f1), [3 1]) && isequal(f1, [0; 0.25; 0.5]);
ok2 = max(abs(p1 - [2407 / 9; 4814 / 3449; 2407 / 6889])) < 1e-10;
[c1, f2] = pcov(x4, 1, 4, 1);
ok3 = isequal(f2, f1) && max(abs(c1 - [7 / 9; 14 / 149; 7 / 289])) < 1e-10;
ok4 = abs(c1(1) - 7 / 9) < 1e-10;

N = 128;
n = (0:N - 1)';
xs = cos(2 * pi * 0.125 * n) + 0.5 * cos(2 * pi * 0.3125 * n);
[ps, fs] = pburg(xs, 4, 512, 1);
ok5 = max(abs(pburg(2 * xs, 4, 512, 1) - 4 * ps)) < 1e-8;
[mx, im] = max(ps);
ok6 = abs(fs(im) - 0.125) < 1 / 512 + 1e-12;
band2 = fs >= 0.30 & fs <= 0.32;
[m2, i2] = max(ps .* band2);
ok7 = abs(fs(i2) - 0.3125) < 1 / 512 + 1e-12 && m2 > 2 * ps(end);
ok8 = all(ps >= 0) && all(isfinite(ps));

xp = xs + 0.05 * cos(2 * pi * 0.41 * n);
[pc, fc] = pcov(xp, 4, 512, 1);
[mc, ic] = max(pc);
ok9 = abs(fc(ic) - 0.125) < 0.01;
b2 = fc >= 0.30 & fc <= 0.32;
[m2c, i2c] = max(pc .* b2);
ok10 = abs(fc(i2c) - 0.3125) < 0.01;
b3 = fc >= 0.40 & fc <= 0.42;
[m3c, i3c] = max(pc .* b3);
ok11 = abs(fc(i3c) - 0.41) < 0.01;
ok12 = max(abs(pcov(2 * xp, 4, 512, 1) - 4 * pc)) < 1e-8 && all(pc >= 0);

[pd, fd] = pburg(xs);
ok13 = isequal(size(pd), [129 1]) && isequal(size(fd), [129 1]) && fd(1) == 0 && abs(fd(end) - 0.5) < 1e-12;
ok14 = max(abs(pd - pburg(xs, 4, 256, 1))) < 1e-12;
[pf, ff] = pburg(xs, 4, 512, 2);
ok15 = abs(ff(end) - 1) < 1e-12 && max(abs(pf - ps / 2)) < 1e-10;
[pc2, fc2] = pcov(xs, 4);
ok16 = isequal(size(pc2), [129 1]) && isequal(size(fc2), [129 1]);
[pc3, fc3] = pcov(xs, 4, 256, 2);
ok17 = abs(fc3(end) - 1) < 1e-12 && max(abs(pc3 - pcov(xs, 4, 256, 1) / 2)) < 1e-10;

Nc = 32;
nc = (0:Nc - 1)';
xc = exp(1i * 2 * pi * 0.2 * nc) + 0.1 * cos(0.7 * nc);
[pcx, fx] = pburg(xc, 2, 64, 1);
ok18 = isequal(size(pcx), [64 1]) && isequal(size(fx), [64 1]) && abs(fx(1) + 0.5) < 1e-12 && abs(fx(end) - (0.5 - 1 / 64)) < 1e-12 && all(pcx >= 0);
[pcxc, fxc] = pcov(xc, 2, 64, 1);
ok19 = isequal(size(pcxc), [64 1]) && all(pcxc >= 0) && abs(fxc(1) + 0.5) < 1e-12;

Nm = 64;
nm = (0:Nm - 1)';
xm = cos(2 * pi * 0.25 * nm);
[pm, fm] = pmtm(xm, 4, 256, 1);
ok20 = isequal(size(pm), [129 1]) && isequal(size(fm), [129 1]) && fm(1) == 0 && abs(fm(end) - 0.5) < 1e-12;
[mxm, imx] = max(pm);
ok21 = fm(imx) >= 0.20 && fm(imx) <= 0.30;
band = fm >= 0.15 & fm <= 0.35;
ok22 = sum(pm(band)) / sum(pm) > 0.9;
ok23 = abs(sum(pm) / 256 - 0.5) < 1e-9;
ok24 = max(abs(pmtm(2 * xm, 4, 256, 1) - 4 * pm)) < 1e-10;
[pmfs, ffs] = pmtm(xm, 4, 256, 2);
ok25 = abs(ffs(end) - 1) < 1e-12 && max(abs(pmfs - pm / 2)) < 1e-10;
[pmd, fmd] = pmtm(xm);
ok26 = isequal(size(pmd), [129 1]) && max(abs(pmd - pm)) < 1e-12;
[pmc, fmc] = pmtm(exp(1i * 2 * pi * 0.25 * nm), 4, 256, 1);
ok27 = isequal(size(pmc), [256 1]) && abs(fmc(1) + 0.5) < 1e-12 && abs(fmc(end) - (0.5 - 1 / 256)) < 1e-12;
[mxc, ixc] = max(pmc);
ok28 = abs(fmc(ixc) - 0.25) <= 0.02;
ok29 = abs(sum(pmc) / 256 - 1) < 1e-9;
[pm1, fm1] = pmtm(ones(Nm, 1), 4, 256, 1);
[mx1, ix1] = max(pm1);
ok30 = fm1(ix1) <= 0.05 && sum(pm1(fm1 <= 0.15)) / sum(pm1) > 0.9 && abs(sum(pm1) / 256 - 1) < 1e-9;
[pmw, fmw] = pmtm(xm, 2, 256, 1);
ok31 = max(abs(pmw - pm)) > 1e-6 && all(pmw >= 0);

ok32 = false;
try
  pburg([1 2; 3 4]);
catch
  ok32 = true;
end
ok33 = false;
try
  pburg([1 2 3], 0);
catch
  ok33 = true;
end
ok34 = false;
try
  pburg([1 2 3], 3);
catch
  ok34 = true;
end
ok35 = false;
try
  pburg([1 2 3], 1, 0);
catch
  ok35 = true;
end
ok36 = false;
try
  pburg([1 2 3], 1, 4, 0);
catch
  ok36 = true;
end
ok37 = false;
try
  pcov([1 2 3], 2);
catch
  ok37 = true;
end
ok38 = false;
try
  pcov(ones(2, 2), 1);
catch
  ok38 = true;
end
ok39 = false;
try
  pcov([1 2 3], 1, 1.5);
catch
  ok39 = true;
end
ok40 = false;
try
  pcov([1 2 3], 1, 4, -1);
catch
  ok40 = true;
end
ok41 = false;
try
  pmtm(ones(2, 2));
catch
  ok41 = true;
end
ok42 = false;
try
  pmtm(1:4, 0);
catch
  ok42 = true;
end
ok43 = false;
try
  pmtm(1:4, 4, 0);
catch
  ok43 = true;
end
ok44 = false;
try
  pmtm(1:4, 4, 8, 0);
catch
  ok44 = true;
end
ok45 = false;
try
  pmtm([1 NaN 2]);
catch
  ok45 = true;
end
ok46 = false;
try
  pburg([1 NaN 2]);
catch
  ok46 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46]);

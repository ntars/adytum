ok1 = abs(nbinpdf(0, 1, 0.5) - 0.5) < 1e-12 && abs(nbinpdf(1, 1, 0.5) - 0.25) < 1e-12;
ok2 = abs(nbincdf(1, 1, 0.5) - 0.75) < 1e-12;
ok3 = nbininv(0.75, 1, 0.5) == 1;
r = nbinrnd(2, 0.5);
ok4 = r >= 0 && r == fix(r);
g = geornd(0.5);
ok5 = g >= 0 && g == fix(g);
result = double([ok1 ok2 ok3 ok4 ok5]);

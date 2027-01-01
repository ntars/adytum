% griddedInterpolant/scatteredInterpolant/chi2gof/fitdist (analytic).
F = griddedInterpolant([0 1 2 3], [0 1 4 9]);
ok1 = strcmp(F.Method, 'linear') && strcmp(F.ExtrapolationMethod, 'linear');
ok2 = isequal(F.GridVectors{1}, [0 1 2 3]) && isequal(F.Values, [0 1 4 9]);
ok3 = abs(F(1.5) - 2.5) < 1e-12 && isequal(F([0 0.5 2.5]), [0 0.5 6.5]);
ok4 = abs(F(4) - 14) < 1e-12 && abs(F(-1) + 1) < 1e-12;
F.ExtrapolationMethod = 'none';
ok5 = isnan(F(4)) && isnan(F(-1)) && abs(F(1.5) - 2.5) < 1e-12;
F.ExtrapolationMethod = 'nearest';
ok6 = F(4) == 9 && F(-1) == 0;
F.ExtrapolationMethod = 'linear';
F.Method = 'nearest';
ok7 = F(1.4) == 1 && F(1.5) == 4 && F(2.6) == 9 && F(4) == 9;
F.Method = 'pchip';
ok8 = abs(F(1.5) - pchip([0 1 2 3], [0 1 4 9], 1.5)) < 1e-12 && F(1) == 1 && F(2) == 4;
F.ExtrapolationMethod = 'none';
ok9 = isnan(F(4));
F.ExtrapolationMethod = 'linear';
ok10 = abs(F(4) - 14) < 1e-12;
F.Method = 'spline';
ok11 = abs(F(1.5) - spline([0 1 2 3], [0 1 4 9], 1.5)) < 1e-12;

F2 = griddedInterpolant([10 20 30]);
ok12 = isequal(F2.GridVectors{1}, [1 2 3]) && abs(F2(1.5) - 15) < 1e-12 && F2(3) == 30;
F3 = griddedInterpolant([0 2], [1 5]);
ok13 = abs(F3(1) - 3) < 1e-12;
V2 = [0 2; 1 3; 2 4];
F4 = griddedInterpolant({0:2, 0:1}, V2);
ok14 = abs(F4(0.5, 0.5) - 1.5) < 1e-12 && abs(F4(0, 1) - 2) < 1e-12;
ok15 = isequal(F4([0 1 2], [0 0 0]), [0 1 2]) && isequal(F4([0.5 1.5], [0.5 0.5]), [1.5 2.5]);
Q = [0.5 0.5; 1.5 1.5];
ok16 = isequal(size(F4(Q)), [2 1]) && max(abs(F4(Q) - [1.5; 4.5])) < 1e-12;
F5 = griddedInterpolant(0:2, 0:1, V2);
ok17 = abs(F5(0.5, 0.5) - 1.5) < 1e-12;
F4.ExtrapolationMethod = 'none';
ok18 = isnan(F4(3, 0));
F4.ExtrapolationMethod = 'linear';
ok19 = abs(F4(3, 0) - 3) < 1e-12;
F4.ExtrapolationMethod = 'nearest';
ok20 = F4(3, 0) == 2;
F6 = griddedInterpolant({0:2, 0:1}, V2, 'Method', 'nearest');
ok21 = F6(0.4, 0.6) == 2;
F7 = griddedInterpolant([0 1 2], [0 1 4], 'pchip', 'nearest');
ok22 = strcmp(F7.Method, 'pchip') && strcmp(F7.ExtrapolationMethod, 'nearest');
V3 = reshape(1:8, 2, 2, 2);
F8 = griddedInterpolant({1:2, 1:2, 1:2}, V3);
ok23 = abs(F8(1.5, 1.5, 1.5) - 4.5) < 1e-12 && F8(1, 1, 1) == 1;
ok24 = isequal(F8([1 2], [1 1], [2 2]), [5 6]);
F9 = griddedInterpolant([3 2 1 0], [9 4 1 0]);
ok25 = abs(F9(1.5) - 2.5) < 1e-12 && abs(F9(2.5) - 6.5) < 1e-12 && abs(F9(4) - 14) < 1e-12;
ok26 = false;
try
  griddedInterpolant([0 2 1], [1 2 3]);
catch
  ok26 = true;
end
ok27 = false;
try
  griddedInterpolant([0 1 2], [1 2]);
catch
  ok27 = true;
end
ok28 = false;
try
  griddedInterpolant({0:2, 0:1}, [1 2 3]);
catch
  ok28 = true;
end
ok29 = false;
try
  Fb = griddedInterpolant([0 1 2], [0 1 4]);
  Fb.Method = 'bogus';
  Fb(1);
catch
  ok29 = true;
end
ok30 = false;
try
  griddedInterpolant({0:2, 0:1}, V2, 'pchip');
catch
  ok30 = true;
end
ok31 = false;
try
  Fb2 = griddedInterpolant({0:2, 0:1}, V2);
  Fb2([1 2 3]);
catch
  ok31 = true;
end
ok32 = false;
try
  Fb3 = griddedInterpolant({0:2, 0:1}, V2);
  Fb3([1 2], [1 2 3]);
catch
  ok32 = true;
end
ok33 = false;
try
  griddedInterpolant({0:2, 0:1}, V2, 'Bogus', 1);
catch
  ok33 = true;
end
ok34 = false;
try
  Fb4 = griddedInterpolant();
  Fb4(1);
catch
  ok34 = true;
end
ok35 = false;
try
  Fb5 = griddedInterpolant([0 1 2], [0 1 4]);
  Fb5.ExtrapolationMethod = 'bogus';
  Fb5(1);
catch
  ok35 = true;
end

P = [0 0; 1 0; 0 1; 1 1; 0.5 0.5];
v = [1; 3; 4; 6; 3.5];
S = scatteredInterpolant(P, v);
ok36 = strcmp(S.Method, 'linear') && strcmp(S.ExtrapolationMethod, 'linear');
ok37 = abs(S(0.25, 0.5) - 3) < 1e-12 && abs(S(0.5, 0.25) - 2.75) < 1e-12;
ok38 = S(0, 0) == 1 && S(1, 1) == 6 && abs(S(0.5, 0.5) - 3.5) < 1e-12;
ok39 = abs(S(2, 0) - 5) < 1e-12 && abs(S(-1, -1) + 4) < 1e-12;
ok40 = isequal(S([0.25 0.5], [0.5 0.25]), [3 2.75]);
ok41 = max(abs(S(P) - v)) < 1e-12;
ok42 = isequal(S(0.25, [0.5 0.25]), [3 2.25]);
S.ExtrapolationMethod = 'none';
ok43 = isnan(S(2, 0)) && abs(S(0.25, 0.5) - 3) < 1e-12;
S.ExtrapolationMethod = 'nearest';
ok44 = S(2, 0) == 3 && S(-1, -1) == 1;
S.Method = 'nearest';
S.ExtrapolationMethod = 'none';
ok45 = S(2, 0) == 3 && abs(S(0.4, 0.4) - 3.5) < 1e-12 && S(0, 0) == 1;
S2 = scatteredInterpolant([0; 1; 0], [0; 0; 1], [1; 3; 4]);
ok46 = abs(S2(0.5, 0.25) - 2.75) < 1e-12;
S2.ExtrapolationMethod = 'none';
ok47 = isnan(S2(2, 0));
x3 = [0; 1; 0; 1; 0; 1; 0; 1];
y3 = [0; 0; 1; 1; 0; 0; 1; 1];
z3 = [0; 0; 0; 0; 1; 1; 1; 1];
v3 = x3 + 2 * y3 + 3 * z3;
S3 = scatteredInterpolant(x3, y3, z3, v3, 'Method', 'nearest');
ok48 = S3(1, 1, 1) == 6 && S3(0.9, 0.1, 0.1) == 1 && S3(0.1, 0.9, 0.1) == 2 && S3(0.1, 0.1, 0.9) == 3 && S3(0, 0, 0) == 0;
Pq = [0.9 0.1 0.1; 0.1 0.9 0.1];
ok49 = isequal(S3(Pq), [1; 2]);
ok50 = false;
try
  scatteredInterpolant([0; 1; 0], [0; 0; 1], [0; 0; 0], [1; 2; 3]);
catch
  ok50 = true;
end
ok51 = false;
try
  Sx = scatteredInterpolant([0 0; 1 0; 2 0], [1; 2; 3]);
  Sx(0.5, 0);
catch
  ok51 = true;
end
ok52 = false;
try
  scatteredInterpolant([0 0; 0 0; 1 1], [1; 2; 3]);
catch
  ok52 = true;
end
ok53 = false;
try
  scatteredInterpolant([0 0; 1 0], [1; 2; 3]);
catch
  ok53 = true;
end
ok54 = false;
try
  scatteredInterpolant([0 0; 1 0; 0 1], [1; 2; 3], 'Method', 'natural');
catch
  ok54 = true;
end
ok55 = false;
try
  scatteredInterpolant([0 0; 1 0; 0 1], [1; 2; 3], 'Bogus', 1);
catch
  ok55 = true;
end
ok56 = false;
try
  Sx2 = scatteredInterpolant([0 0; 1 0; 0 1], [1; 2; 3]);
  Sx2([0 0 0]);
catch
  ok56 = true;
end
ok57 = false;
try
  Sx3 = scatteredInterpolant();
  Sx3(0, 0);
catch
  ok57 = true;
end
ok58 = false;
try
  scatteredInterpolant([0 0 0 0; 1 1 1 1], [1; 2]);
catch
  ok58 = true;
end

x = [1 1 1 2 2 2 3 3 3];
[h, p, st] = chi2gof(x, 'Edges', [0.5 1.5 2.5 3.5], 'Expected', [3 3 3]);
ok59 = h == false && abs(p - 1) < 1e-12 && abs(st.chi2stat) < 1e-12 && st.df == 2;
ok60 = isequal(st.O, [3; 3; 3]) && isequal(st.E, [3; 3; 3]) && isequal(st.edges, [0.5 1.5 2.5 3.5]);
x2 = [1 1 1 2 2 3];
[h2, p2, st2] = chi2gof(x2, 'Edges', [0.5 1.5 2.5 3.5], 'Expected', [2 2 2]);
ok61 = h2 == false && abs(st2.chi2stat - 1) < 1e-12 && st2.df == 2 && abs(p2 - exp(-0.5)) < 1e-10;
x3c = [ones(1, 10) 2 3];
[h3, p3, st3] = chi2gof(x3c, 'Edges', [0.5 1.5 2.5 3.5], 'Expected', [4 4 4]);
ok62 = h3 == true && abs(st3.chi2stat - 13.5) < 1e-12 && abs(p3 - exp(-6.75)) < 1e-10;
fh = @(t) min(max(floor(t), 0), 3) / 3;
[h4, p4, st4] = chi2gof(x, 'Edges', [0.5 1.5 2.5 3.5], 'CDF', fh);
ok63 = h4 == false && abs(p4 - 1) < 1e-12 && abs(st4.chi2stat) < 1e-12 && st4.df == 2 && max(abs(st4.E - [3; 3; 3])) < 1e-12;
[h5, p5, st5] = chi2gof(x, 'Edges', [0.5 1.5 2.5 3.5], 'CDF', fh, 'NParams', 1);
ok64 = st5.df == 1 && abs(p5 - 1) < 1e-12;
xn = [0 0 1 1 2 2 3 3];
[hn, pn, stn] = chi2gof(xn, 'Edges', [-Inf 0.5 1.5 2.5 Inf], 'CDF', 'normal');
mu = mean(xn);
sg = std(xn);
En = 8 * [normcdf(0.5, mu, sg), normcdf(1.5, mu, sg) - normcdf(0.5, mu, sg), normcdf(2.5, mu, sg) - normcdf(1.5, mu, sg), 1 - normcdf(2.5, mu, sg)];
statn = sum((2 - En) .^ 2 ./ En);
ok65 = stn.df == 1 && abs(stn.chi2stat - statn) < 1e-10 && abs(pn - (1 - chi2cdf(statn, 1))) < 1e-10 && hn == (pn < 0.05);
xp = [0 0 1 1 2];
[hp, pp, stp] = chi2gof(xp, 'Edges', [-Inf 0.5 1.5 2.5 Inf], 'CDF', 'poisson');
lam = mean(xp);
Ep = 5 * [poisscdf(0.5, lam), poisscdf(1.5, lam) - poisscdf(0.5, lam), poisscdf(2.5, lam) - poisscdf(1.5, lam), 1 - poisscdf(2.5, lam)];
Epc = Ep(:);
statp = sum(([2; 2; 1; 0] - Epc) .^ 2 ./ Epc);
ok66 = stp.df == 2 && abs(stp.chi2stat - statp) < 1e-10 && abs(pp - (1 - chi2cdf(statp, 2))) < 1e-10;
du = makedist('Uniform', 0, 3);
[hu, pu, stu] = chi2gof([0.5 1.5 2.5 0.5 1.5 2.5], 'Edges', [0 1 2 3], 'CDF', du);
ok67 = hu == false && abs(stu.chi2stat) < 1e-12 && stu.df == 2 && abs(pu - 1) < 1e-12;
[hd, pd, std_] = chi2gof(1:10);
ok68 = numel(std_.edges) == 11 && std_.df == 7 && sum(std_.O) == 10 && abs(sum(std_.E) - 10) < 1e-9 && pd >= 0 && pd <= 1 && islogical(hd);
[hb, pb, stb] = chi2gof(1:10, 'NBins', 5);
ok69 = numel(stb.edges) == 6 && stb.df == 2 && sum(stb.O) == 10 && abs(sum(stb.E) - 10) < 1e-9;
[hf, pf, stf] = chi2gof([0 1 2 3 4], 'Edges', [1 2 3], 'Expected', [1.5 1.5]);
ok70 = isequal(stf.O, [2; 1]) && stf.df == 1 && abs(stf.chi2stat - 1 / 3) < 1e-12 && abs(pf - (1 - chi2cdf(1 / 3, 1))) < 1e-10;
ok71 = false;
try
  chi2gof([]);
catch
  ok71 = true;
end
ok72 = false;
try
  chi2gof([1 2; 3 4]);
catch
  ok72 = true;
end
ok73 = false;
try
  chi2gof([1 NaN 2]);
catch
  ok73 = true;
end
ok74 = false;
try
  chi2gof([1 2 3], 'Edges', [1 2 2]);
catch
  ok74 = true;
end
ok75 = false;
try
  chi2gof([1 2 3], 'Edges', [1]);
catch
  ok75 = true;
end
ok76 = false;
try
  chi2gof([1 2 3], 'Edges', [1 Inf 3]);
catch
  ok76 = true;
end
ok77 = false;
try
  chi2gof([1 2 3], 'NBins', 1);
catch
  ok77 = true;
end
ok78 = false;
try
  chi2gof([1 2 3], 'NBins', 1.5);
catch
  ok78 = true;
end
ok79 = false;
try
  chi2gof([1 2 3], 'Edges', [0 1 2 3], 'Expected', [1 2]);
catch
  ok79 = true;
end
ok80 = false;
try
  chi2gof([1 2 3], 'Edges', [0 1 2 3], 'Expected', [0 2 2]);
catch
  ok80 = true;
end
ok81 = false;
try
  chi2gof([1 2 3], 'Edges', [0 1 2 3], 'CDF', 5);
catch
  ok81 = true;
end
ok82 = false;
try
  chi2gof([1 2 3], 'Edges', [0 1 2 3], 'CDF', 'normal');
catch
  ok82 = true;
end
ok83 = false;
try
  chi2gof([5 5 5 5]);
catch
  ok83 = true;
end
ok84 = false;
try
  chi2gof([1 2 3], 'Bogus', 1);
catch
  ok84 = true;
end
ok85 = false;
try
  chi2gof([1 2 3], 'NParams', -1);
catch
  ok85 = true;
end
ok86 = false;
try
  chi2gof([1 2 3], 'Edges');
catch
  ok86 = true;
end

x5 = [1 2 3 4 5];
dN = fitdist(x5, 'Normal');
ok87 = strcmp(dN.Type, 'Normal') && dN.mu == 3 && abs(dN.sigma - std(x5)) < 1e-12;
ok88 = abs(pdf(dN, 3) - normpdf(3, 3, std(x5))) < 1e-12 && cdf(dN, 3) == 0.5 && abs(icdf(dN, 0.5) - 3) < 1e-12;
ok89 = fitdist(x5, 'norm').mu == 3;
dE = fitdist([1 2 3 4], 'Exponential');
ok90 = strcmp(dE.Type, 'Exponential') && dE.mu == 2.5 && abs(pdf(dE, 1) - exppdf(1, 2.5)) < 1e-12;
dG = fitdist(x5, 'Gamma');
[ga, gb] = gamfit(x5);
ok91 = strcmp(dG.Type, 'Gamma') && abs(dG.a - ga) < 1e-12 && abs(dG.b - gb) < 1e-12;
dB = fitdist([0.1 0.3 0.5 0.7 0.9], 'Beta');
[ba, bb] = betafit([0.1 0.3 0.5 0.7 0.9]);
ok92 = strcmp(dB.Type, 'Beta') && abs(dB.a - ba) < 1e-12 && abs(dB.b - bb) < 1e-12;
dL = fitdist([1 2 4 8], 'Lognormal');
[lm, ls] = lognfit([1 2 4 8]);
ok93 = strcmp(dL.Type, 'Lognormal') && abs(dL.mu - lm) < 1e-12 && abs(dL.sigma - ls) < 1e-12;
dR = fitdist([1 2 3 4], 'Rayleigh');
ok94 = strcmp(dR.Type, 'Rayleigh') && abs(dR.sigma - sqrt(7.5 / 2)) < 1e-12;
dU = fitdist([2 5 9], 'Uniform');
ok95 = strcmp(dU.Type, 'Uniform') && dU.a == 2 && dU.b == 9;
dP = fitdist([0 1 1 2 2], 'Poisson');
ok96 = strcmp(dP.Type, 'Poisson') && abs(dP.lambda - 1.2) < 1e-12 && abs(pdf(dP, 2) - poisspdf(2, 1.2)) < 1e-12;
dBin = fitdist([0 1 2 2 3], 'Binomial', 'NTrials', 4);
ok97 = strcmp(dBin.Type, 'Binomial') && dBin.n == 4 && abs(dBin.p - 0.4) < 1e-12 && abs(pdf(dBin, 2) - binopdf(2, 4, 0.4)) < 1e-12;
xw = 2 * (-log(1 - (1:99) / 100)) .^ (1 / 3);
dW = fitdist(xw, 'Weibull');
ok98 = strcmp(dW.Type, 'Weibull') && abs(dW.a - 2) < 0.2 && abs(dW.b - 3) < 0.2;
ok99 = false;
try
  fitdist([], 'Normal');
catch
  ok99 = true;
end
ok100 = false;
try
  fitdist([1 2; 3 4], 'Normal');
catch
  ok100 = true;
end
ok101 = false;
try
  fitdist([1 NaN 2], 'Normal');
catch
  ok101 = true;
end
ok102 = false;
try
  fitdist(x5, 'Bogus');
catch
  ok102 = true;
end
ok103 = false;
try
  fitdist([3 3 3], 'Normal');
catch
  ok103 = true;
end
ok104 = false;
try
  fitdist([0 1 2], 'Lognormal');
catch
  ok104 = true;
end
ok105 = false;
try
  fitdist([0 1 2], 'Gamma');
catch
  ok105 = true;
end
ok106 = false;
try
  fitdist([0 0.5 1], 'Beta');
catch
  ok106 = true;
end
ok107 = false;
try
  fitdist([-1 2 3], 'Exponential');
catch
  ok107 = true;
end
ok108 = false;
try
  fitdist([1 1.5 2], 'Poisson');
catch
  ok108 = true;
end
ok109 = false;
try
  fitdist([0 1 2], 'Binomial');
catch
  ok109 = true;
end
ok110 = false;
try
  fitdist([0 1 5], 'Binomial', 'NTrials', 4);
catch
  ok110 = true;
end
ok111 = false;
try
  fitdist([0 1 2], 'Binomial', 'NTrials', 1.5);
catch
  ok111 = true;
end
ok112 = false;
try
  fitdist(x5, 'Normal', 'Bogus', 1);
catch
  ok112 = true;
end
ok113 = false;
try
  fitdist(x5, 'Normal', 'NTrials', 5);
catch
  ok113 = true;
end
ok114 = false;
try
  fitdist([0 0 0], 'Rayleigh');
catch
  ok114 = true;
end
ok115 = false;
try
  fitdist([4 4 4], 'Uniform');
catch
  ok115 = true;
end
ok116 = false;
try
  fitdist([2 2 2], 'Weibull');
catch
  ok116 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46 ok47 ok48 ok49 ok50 ok51 ok52 ok53 ok54 ok55 ok56 ok57 ok58 ok59 ok60 ok61 ok62 ok63 ok64 ok65 ok66 ok67 ok68 ok69 ok70 ok71 ok72 ok73 ok74 ok75 ok76 ok77 ok78 ok79 ok80 ok81 ok82 ok83 ok84 ok85 ok86 ok87 ok88 ok89 ok90 ok91 ok92 ok93 ok94 ok95 ok96 ok97 ok98 ok99 ok100 ok101 ok102 ok103 ok104 ok105 ok106 ok107 ok108 ok109 ok110 ok111 ok112 ok113 ok114 ok115 ok116]);

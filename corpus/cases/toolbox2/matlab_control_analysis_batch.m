% allmargin/append/connect/pid (analytic).
s = tf(2, [0.5 1.5 1 0]);
S = allmargin(s);
ok1 = abs(S.GainMargin - 1.5) < 1e-6 && abs(S.GMFrequency - sqrt(2)) < 1e-5;
w = S.PMFrequency;
ok2 = abs(abs(freqresp(s, w)) - 1) < 1e-6 && w > 1.14 && w < 1.15;
pm_formula = 90 - atan(w) * 180 / pi - atan(0.5 * w) * 180 / pi;
ok3 = abs(S.PhaseMargin - pm_formula) < 1e-6 && S.Stable == true;
ok4 = abs(S.DelayMargin - S.PhaseMargin * pi / 180 / S.PMFrequency) < 1e-12;
ok5 = isequal(S.DMFrequency, S.PMFrequency) && isfield(S, 'GainMargin') && isfield(S, 'PhaseMargin');

S2 = allmargin(tf(4, [0.5 1.5 1 0]));
ok6 = abs(S2.GainMargin - 0.75) < 1e-6 && S2.Stable == false && abs(S2.GMFrequency - sqrt(2)) < 1e-5;

S3 = allmargin(tf(2, [1 1]));
ok7 = abs(S3.PhaseMargin - 120) < 1e-6 && abs(S3.PMFrequency - sqrt(3)) < 1e-5;
ok8 = isinf(S3.GainMargin) && isnan(S3.GMFrequency) && S3.Stable == true;

S4 = allmargin(zpk([], -1, 2));
ok9 = abs(S4.PhaseMargin - 120) < 1e-6 && abs(S4.PMFrequency - sqrt(3)) < 1e-5;

S5 = allmargin(ss(0, 1, 1, 0));
ok10 = abs(S5.PhaseMargin - 90) < 1e-6 && abs(S5.PMFrequency - 1) < 1e-6 && S5.Stable == true;

S6 = allmargin(pid(2, 3));
ok11 = S6.Stable == true && isinf(S6.PhaseMargin) && isinf(S6.GainMargin);

ok12 = false;
try
  allmargin(3);
catch
  ok12 = true;
end
ok13 = false;
try
  allmargin(ss(eye(2), eye(2), eye(2), zeros(2)));
catch
  ok13 = true;
end
ok14 = false;
try
  allmargin(struct('Type', 'bogus'));
catch
  ok14 = true;
end

sa = append(tf(1, [1 1]), tf(1, [1 2]));
ok15 = strcmp(sa.Type, 'ss') && isequal(size(sa.A), [2 2]) && isequal(size(sa.B), [2 2]);
ok16 = max(abs(sa.A - [-1 0; 0 -2])) == 0 && max(abs(sa.B - eye(2))) == 0;
ok17 = max(abs(sa.C - eye(2))) == 0 && max(abs(sa.D)) == 0;
[n1, d1] = ss2tf(sa.A, sa.B, sa.C, sa.D, 1);
[n2, d2] = ss2tf(sa.A, sa.B, sa.C, sa.D, 2);
ok18 = max(abs(conv(n1, [1 1]) - d1)) < 1e-12;
ok19 = max(abs(n2)) < 1e-12;
sc = append(tf(2, 1), tf(1, [1 1]));
ok20 = isequal(size(sc.A), [1 1]) && isequal(size(sc.B), [1 2]) && isequal(size(sc.C), [2 1]);
ok21 = isequal(sc.D, [2 0; 0 0]) && sc.A == -1;
sz = append(zpk([], -2, 3), 2);
ok22 = sz.A == -2 && isequal(sz.D, [0 0; 0 2]);
ok23 = false;
try
  append();
catch
  ok23 = true;
end
ok24 = false;
try
  append(struct('Type', 'bogus'));
catch
  ok24 = true;
end

si = ss(0, 1, 1, 0);
scl = connect(si, -1, 1, 1);
ok25 = scl.A == -1 && scl.B == 1 && scl.C == 1 && scl.D == 0;
sap = append(tf(1, [1 1]), tf(1, [1 1]));
scc = connect(sap, [0 -1; 1 0], 1, 2);
[nc, dc] = ss2tf(scc.A, scc.B, scc.C, scc.D, 1);
ok26 = max(abs(nc - 1)) < 1e-12 && max(abs(dc - [1 2 2])) < 1e-12;
ok27 = false;
try
  connect(sap, [0 -1; 1 0], 1, 3);
catch
  ok27 = true;
end
ok28 = false;
try
  connect(sap, [0 -1], 1, 2);
catch
  ok28 = true;
end
ok29 = false;
try
  connect(ss(0, 1, 1, 1), 1, 1, 1);
catch
  ok29 = true;
end
ok30 = false;
try
  connect(sap, [0 -1; 1 0], [1 1], 2);
catch
  ok30 = true;
end
ok31 = false;
try
  connect(tf(1, [1 1]), -1, 1, 1);
catch
  ok31 = true;
end

c0 = pid();
ok32 = strcmp(c0.Type, 'pid') && c0.Kp == 1 && c0.Ki == 0 && c0.Kd == 0 && c0.Tf == 0;
c1 = pid(5);
ok33 = c1.Kp == 5 && c1.Ki == 0 && c1.Kd == 0;
c2 = pid(5, 2);
ok34 = c2.Kp == 5 && c2.Ki == 2 && c2.Kd == 0 && c2.Tf == 0;
c3 = pid(2, 3, 4);
wc = [1 2];
H3 = freqresp(c3, wc);
ok35 = max(abs(H3 - (2 + 3 ./ (1i * wc) + 4 * (1i * wc)))) < 1e-12;
c4 = pid(2, 3, 4, 0.5);
H4 = freqresp(c4, wc);
ok36 = max(abs(H4 - (2 + 3 ./ (1i * wc) + 4 * (1i * wc) ./ (0.5 * (1i * wc) + 1)))) < 1e-12;
ok37 = isinf(dcgain(pid(2, 3))) && dcgain(pid(2, 0, 1)) == 2;
ok38 = isequal(sort(pole(pid(2, 3, 4, 0.5))), [-2; 0]);
tfp = tf(c4);
ok39 = max(abs(tfp.Num - [5 3.5 3])) < 1e-12 && max(abs(tfp.Den - [0.5 1 0])) < 1e-12;
cnv = pid('Kp', 7, 'Ki', 2, 'Kd', 1, 'Tf', 0.25);
ok40 = cnv.Kp == 7 && cnv.Ki == 2 && cnv.Kd == 1 && cnv.Tf == 0.25;
ok41 = false;
try
  pid(1, 2, 3, -1);
catch
  ok41 = true;
end
ok42 = false;
try
  pid(1, 2, 'Bogus', 3);
catch
  ok42 = true;
end
ok43 = false;
try
  pid(1, 2, 3, 4, 'Kp', 5, 'Ki');
catch
  ok43 = true;
end
ok44 = false;
try
  pid(1, 'Ki', 2, 3);
catch
  ok44 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44]);


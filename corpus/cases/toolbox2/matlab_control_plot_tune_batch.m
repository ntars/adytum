% pzmap/rlocus/bodeplot/pidtune (analytic).
sys = tf([1 3], [1 4 5]);
[p, z] = pzmap(sys);
ok1 = isequal(size(p), [2 1]) && isequal(size(z), [1 1]) && abs(z + 3) < 1e-12;
ok2 = max(abs(sort(real(p)) - [-2; -2])) < 1e-12 && max(abs(sort(imag(p)) - [-1; 1])) < 1e-12;
[p2, z2] = pzmap(zpk([-3], [-2 + 1i, -2 - 1i], 1));
ok3 = max(abs(sort(p) - sort(p2))) < 1e-12 && abs(z - z2) < 1e-12;
[A, B, C, D] = tf2ss([1 3], [1 4 5]);
[p3, z3] = pzmap(ss(A, B, C, D));
ok4 = max(abs(sort(p) - sort(p3))) < 1e-12 && abs(z - z3) < 1e-12;
[p4, z4] = pzmap(pid(2, 1));
ok5 = abs(p4) < 1e-12 && abs(z4 + 0.5) < 1e-12;
ok6 = false;
try
  pzmap(3);
catch
  ok6 = true;
end
ok7 = false;
try
  pzmap(struct('Type', 'bogus'));
catch
  ok7 = true;
end
figure;
pzmap(sys);
saveas(gcf, '/tmp/adytum_pzmap_case.png');
ok8 = exist('/tmp/adytum_pzmap_case.png', 'file') > 0;
close all;

sysr = tf(1, [1 2 0]);
[r, k] = rlocus(sysr, [0 1 3]);
ok9 = isequal(size(r), [3 2]) && isequal(size(k), [3 1]) && max(abs(k - [0; 1; 3])) == 0;
ok10 = max(abs(polyval([1 2 0], r(1, :)))) < 1e-10 && min(abs(r(1, :) - 0)) < 1e-10 && min(abs(r(1, :) + 2)) < 1e-10;
ok11 = max(abs(r(2, :) + 1)) < 1e-10;
ok12 = max(abs(real(r(3, :)) + 1)) < 1e-10 && max(abs(sort(imag(r(3, :))) - [-sqrt(2), sqrt(2)])) < 1e-10;
sysr2 = tf(1, [1 3 2]);
r2 = rlocus(sysr2, 2);
r3 = rlocus(zpk([], [-1 -2], 1), 2);
[A2, B2, C2, D2] = tf2ss(1, [1 3 2]);
r4 = rlocus(ss(A2, B2, C2, D2), 2);
ok13 = max(abs(real(r2) + 1.5)) < 1e-10 && max(abs(sort(imag(r2)) - [-sqrt(1.75), sqrt(1.75)])) < 1e-10;
ok14 = max(abs(sort(r2) - sort(r3))) < 1e-10 && max(abs(sort(r2) - sort(r4))) < 1e-10;
[rd, kd] = rlocus(sysr);
ok15 = isequal(size(rd), [200 2]) && isequal(size(kd), [200 1]) && kd(1) == 0 && abs(kd(end) - 20000) < 1e-9;
figure;
rlocus(sysr);
saveas(gcf, '/tmp/adytum_rlocus_case.png');
ok16 = exist('/tmp/adytum_rlocus_case.png', 'file') > 0;
close all;
ok17 = false;
try
  rlocus(3);
catch
  ok17 = true;
end
ok18 = false;
try
  rlocus(sysr, -1);
catch
  ok18 = true;
end
ok19 = false;
try
  rlocus(sysr, [1 NaN]);
catch
  ok19 = true;
end
ok20 = false;
try
  rlocus(struct('Type', 'bogus'), 1);
catch
  ok20 = true;
end

w = [0.1 1 10];
hb = bodeplot(tf(1, [1 1]), w);
ok21 = strcmp(hb.Type, 'bodeplot') && max(abs(hb.Frequency - w)) == 0;
mag_ref = 20 * log10(1 ./ sqrt(1 + w .^ 2));
ph_ref = -atan(w) * 180 / pi;
ok22 = max(abs(hb.Magnitude - mag_ref)) < 1e-10 && max(abs(hb.Phase - ph_ref)) < 1e-10;
hb2 = bodeplot(zpk([], [-1], 1), [1 10]);
[A3, B3, C3, D3] = tf2ss(1, [1 1]);
hb3 = bodeplot(ss(A3, B3, C3, D3), [1 10]);
ok23 = max(abs(hb2.Magnitude - hb3.Magnitude)) < 1e-10 && max(abs(hb2.Phase - hb3.Phase)) < 1e-10;
hb4 = bodeplot(tf(1, [1 1]));
ok24 = numel(hb4.Frequency) == 101 && abs(hb4.Frequency(1) - 0.01) < 1e-12 && abs(hb4.Frequency(end) - 100) < 1e-12;
hb5 = bodeplot(pid(2, 1), [1 2]);
ok25 = abs(hb5.Magnitude(1) - 20 * log10(sqrt(5))) < 1e-10 && abs(hb5.Phase(1) + atan(0.5) * 180 / pi) < 1e-10;
ok26 = false;
try
  bodeplot(3);
catch
  ok26 = true;
end
ok27 = false;
try
  bodeplot(tf(1, [1 1]), [1 0]);
catch
  ok27 = true;
end
ok28 = false;
try
  bodeplot(tf(1, [1 1]), [1 NaN]);
catch
  ok28 = true;
end
ok29 = false;
try
  bodeplot(tf(1, [1 1]), [1 2; 3 4]);
catch
  ok29 = true;
end
close all;

[C1, info1] = pidtune(tf(1, [1 1]), 'PI');
th1 = (60 - 180 + 45) * pi / 180;
Kp1 = sqrt(2) * cos(th1);
Ki1 = -sqrt(2) * sin(th1);
ok30 = strcmp(C1.Type, 'pid') && abs(C1.Kp - Kp1) < 1e-12 && abs(C1.Ki - Ki1) < 1e-12 && C1.Kd == 0 && C1.Tf == 0;
ok31 = strcmp(info1.Type, 'PI') && abs(info1.CrossoverFrequency - 1) < 1e-9 && abs(info1.PhaseMargin - 60) < 1e-8 && info1.ClosedLoopStable == true;
L1 = freqresp(tf(1, [1 1]), 1) * freqresp(C1, 1);
ok32 = abs(abs(L1) - 1) < 1e-12 && abs(180 + angle(L1) * 180 / pi - 60) < 1e-8;
[C2, info2] = pidtune(tf(1, [1 0]), 'PI');
ok33 = abs(C2.Kp - cos(-30 * pi / 180)) < 1e-12 && abs(C2.Ki - 0.5) < 1e-12 && abs(info2.PhaseMargin - 60) < 1e-8;
[C3, info3] = pidtune(tf(2, [1 1 0]), 'PID');
L3 = freqresp(tf(2, [1 1 0]), info3.CrossoverFrequency) * freqresp(C3, info3.CrossoverFrequency);
ok34 = strcmp(info3.Type, 'PID') && info3.ClosedLoopStable == true && C3.Kd > 0 && C3.Ki > 0;
ok35 = abs(abs(L3) - 1) < 1e-10 && abs(180 + angle(L3) * 180 / pi - 60) < 1e-8;
[C3b, info3b] = pidtune(tf(2, [1 1 0]), 'PID', 1);
H3b = freqresp(tf(2, [1 1 0]), 1);
ph3b = angle(H3b) * 180 / pi;
t3b = tan((60 - 180 - ph3b) * pi / 180);
M3b = 1 / abs(H3b);
Kp3b = M3b / sqrt(1 + t3b * t3b);
ok36 = abs(C3b.Kp - Kp3b) < 1e-12 && abs(C3b.Kd - Kp3b * (t3b + 0.25)) < 1e-12 && abs(C3b.Ki - Kp3b * 0.25) < 1e-12;
[C4, info4] = pidtune(tf(1, [1 1]), 'PIDF', 1);
H4 = freqresp(tf(1, [1 1]), 1);
t4 = tan((60 - 180 - angle(H4) * 180 / pi) * pi / 180);
f4 = 0.1;
b4 = 0.25 - t4;
a4 = 0.25 * (1 + f4 * f4) / (1 - t4 * f4);
R4 = 1 + a4 * f4 / (1 + f4 * f4);
Kp4 = (1 / abs(H4)) / (R4 * sqrt(1 + t4 * t4));
ok37 = abs(C4.Kp - Kp4) < 1e-12 && abs(C4.Kd - Kp4 * a4) < 1e-12 && abs(C4.Ki - Kp4 * b4) < 1e-12 && abs(C4.Tf - 0.1) < 1e-12;
L4 = H4 * freqresp(C4, 1);
ok38 = abs(abs(L4) - 1) < 1e-12 && abs(180 + angle(L4) * 180 / pi - 60) < 1e-8;
[C5, info5] = pidtune(tf(1, [1 1]), 'P', 2);
ok39 = abs(C5.Kp - sqrt(5)) < 1e-12 && abs(info5.PhaseMargin - (180 - atan(2) * 180 / pi)) < 1e-8;
[C6, info6] = pidtune(tf(1, [1 1]), 'PI', 2, 'PhaseMargin', 45);
[C7, info7] = pidtune(tf(1, [1 1]), 'PI', 2, struct('PhaseMargin', 45));
L6 = freqresp(tf(1, [1 1]), 2) * freqresp(C6, 2);
ok40 = abs(info6.PhaseMargin - 45) < 1e-8 && abs(abs(L6) - 1) < 1e-12 && abs(180 + angle(L6) * 180 / pi - 45) < 1e-8;
ok41 = max(abs(C6.Kp - C7.Kp)) < 1e-12 && max(abs(C6.Ki - C7.Ki)) < 1e-12;
ok42 = false;
try
  pidtune(3);
catch
  ok42 = true;
end
ok43 = false;
try
  pidtune(tf(1, [1 1]), 'PD');
catch
  ok43 = true;
end
ok44 = false;
try
  pidtune(tf(1, [1 1]), 'PI', 1, 'PhaseMargin', 100);
catch
  ok44 = true;
end
ok45 = false;
try
  pidtune(tf(1, [1 1]), 'PI', -1);
catch
  ok45 = true;
end
ok46 = false;
try
  pidtune(tf(2, [1 1 0]), 'PI', 1);
catch
  ok46 = true;
end
ok47 = false;
try
  pidtune(tf(1, [1 1]), 'PI', 1, 'bogus', 1);
catch
  ok47 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ...
  ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46 ok47]);

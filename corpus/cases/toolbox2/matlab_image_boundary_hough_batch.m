% bwboundaries/houghpeaks/houghlines/montage (analytic).
BW = zeros(5, 5);
BW(2:4, 2:4) = 1;
[B, L, N, A] = bwboundaries(BW);
ok1 = N == 1 && numel(B) == 1 && isequal(size(B), [1 1]);
ok2 = isequal(B{1}, [2 2; 2 3; 2 4; 3 4; 4 4; 4 3; 4 2; 3 2]);
ok3 = isequal(L, [0 0 0 0 0; 0 1 1 1 0; 0 1 1 1 0; 0 1 1 1 0; 0 0 0 0 0]);
ok4 = isequal(A, true(1, 1));

R = zeros(5, 5);
R(2, 2:4) = 1;
R(3, [2 4]) = 1;
R(4, 2:4) = 1;
[B2, L2, N2, A2] = bwboundaries(R);
ok5 = N2 == 1 && numel(B2) == 2;
ok6 = isequal(B2{1}, [2 2; 2 3; 2 4; 3 4; 4 4; 4 3; 4 2; 3 2]);
ok7 = isequal(B2{2}, [3 3]);
ok8 = L2(3, 3) == 2 && sum(L2(:) == 1) == 8;
ok9 = isequal(A2, [true; true]);
[B3, L3, N3] = bwboundaries(R, 'noholes');
ok10 = N3 == 1 && numel(B3) == 1 && L3(3, 3) == 0 && sum(L3(:) == 1) == 8;

M = zeros(4, 4);
M(1, 1) = 1;
M(2, 2) = 1;
M(4, 4) = 1;
[B4, L4, N4, A4] = bwboundaries(M);
ok11 = N4 == 2 && numel(B4) == 2;
ok12 = isequal(B4{1}, [1 1; 2 2]) && isequal(B4{2}, [4 4]);
ok13 = isequal(double(A4), eye(2));
[B5, L5, N5] = bwboundaries(M, 4);
ok14 = N5 == 3 && numel(B5) == 3 && isequal(B5{1}, [1 1]) && isequal(B5{2}, [2 2]) && isequal(B5{3}, [4 4]);
[B6, L6, N6] = bwboundaries(R, 'noholes');
ok15 = N6 == 1 && numel(B6) == 1;
ok16 = false;
try
  bwboundaries(ones(2, 2, 2));
catch
  ok16 = true;
end
ok17 = false;
try
  bwboundaries(zeros(0, 0));
catch
  ok17 = true;
end
ok18 = false;
try
  bwboundaries(ones(2, 2), 3);
catch
  ok18 = true;
end
ok19 = false;
try
  bwboundaries(ones(2, 2), 8, 'bogus');
catch
  ok19 = true;
end
ok20 = false;
try
  bwboundaries([1 NaN; 0 1]);
catch
  ok20 = true;
end

H = zeros(5, 5);
H(2, 3) = 10;
H(2, 2) = 9;
H(4, 4) = 8;
H(4, 1) = 7;
H(1, 5) = 6;
P = houghpeaks(H, 2);
ok21 = isequal(P, [2 3; 4 4]);
P2 = houghpeaks(H, 10);
ok22 = isequal(P2, [2 3; 4 4; 4 1; 1 5]);
P3 = houghpeaks(H, 2, 'NHoodSize', [1 1]);
ok23 = isequal(P3, [2 3; 2 2]);
P4 = houghpeaks(H, 5, 'Threshold', 8.5);
ok24 = isequal(P4, [2 3]);
P5 = houghpeaks(H, 5, 'Threshold', 100);
ok25 = isempty(P5) && isequal(size(P5), [0 2]);
P6 = houghpeaks(H, 1, 'Threshold', 10);
ok26 = isequal(P6, [2 3]);
ok27 = false;
try
  houghpeaks(ones(2, 2, 2));
catch
  ok27 = true;
end
ok28 = false;
try
  houghpeaks(H, 0);
catch
  ok28 = true;
end
ok29 = false;
try
  houghpeaks(H, 1, 'NHoodSize', [2 3]);
catch
  ok29 = true;
end
ok30 = false;
try
  houghpeaks(H, 1, 'Threshold', NaN);
catch
  ok30 = true;
end

BWl = zeros(15, 15);
BWl(5, 3:12) = 1;
BWl(2:11, 8) = 1;
th = [-90 0 -45];
rh = -10:10;
Hc = hough(BWl, 'Theta', th, 'Rho', rh);
ok31 = Hc(7, 1) == 10 && Hc(18, 2) == 10;
LNS = houghlines(BWl, th, rh, [7 1; 18 2], 'FillGap', 2, 'MinLength', 5);
ok32 = numel(LNS) == 2 && isstruct(LNS) && isfield(LNS, 'point1') && isfield(LNS, 'rho');
ok33 = isequal(LNS(1).point1, [3 5]) && isequal(LNS(1).point2, [12 5]) && LNS(1).theta == -90 && LNS(1).rho == -4;
ok34 = isequal(LNS(2).point1, [8 2]) && isequal(LNS(2).point2, [8 11]) && LNS(2).theta == 0 && LNS(2).rho == 7;

BWd = zeros(10, 10);
for k = 1:8
  BWd(k, k) = 1;
end
thd = [-45];
rhd = -5:5;
Hd = hough(BWd, 'Theta', thd, 'Rho', rhd);
ok35 = Hd(6, 1) == 8;
Ld = houghlines(BWd, thd, rhd, [6 1], 'FillGap', 2, 'MinLength', 5);
ok36 = numel(Ld) == 1 && isequal(Ld(1).point1, [1 1]) && isequal(Ld(1).point2, [8 8]);

BWg = zeros(10, 15);
BWg(5, 3:7) = 1;
BWg(5, 11:15) = 1;
Lg2 = houghlines(BWg, [-90], -10:10, [7 1], 'FillGap', 2, 'MinLength', 3);
ok37 = numel(Lg2) == 2;
ok38 = isequal(Lg2(1).point1, [3 5]) && isequal(Lg2(1).point2, [7 5]) && isequal(Lg2(2).point1, [11 5]) && isequal(Lg2(2).point2, [15 5]);
Lg4 = houghlines(BWg, [-90], -10:10, [7 1], 'FillGap', 4, 'MinLength', 5);
ok39 = numel(Lg4) == 1 && isequal(Lg4(1).point1, [3 5]) && isequal(Lg4(1).point2, [15 5]);
Lg5 = houghlines(BWg, [-90], -10:10, [7 1], 'FillGap', 2, 'MinLength', 5);
ok40 = isempty(Lg5) && numel(Lg5) == 0 && isstruct(Lg5);
Le = houghlines(BWl, th, rh, zeros(0, 2));
ok41 = isempty(Le) && numel(Le) == 0 && isstruct(Le);
ok42 = false;
try
  houghlines(BWl, th, rh, [99 1]);
catch
  ok42 = true;
end
ok43 = false;
try
  houghlines(BWl, th, rh, [1 1 1]);
catch
  ok43 = true;
end
ok44 = false;
try
  houghlines(BWl, th, rh, [7 1], 'FillGap', -1);
catch
  ok44 = true;
end
ok45 = false;
try
  houghlines(BWl, th, rh, [7 1], 'Bogus', 1);
catch
  ok45 = true;
end
ok46 = false;
try
  houghlines(ones(2, 2, 2), th, rh, [1 1]);
catch
  ok46 = true;
end
ok47 = false;
try
  houghlines(BWl, th, rh, [7 1], 'FillGap');
catch
  ok47 = true;
end

[h1, M1] = montage([1 2; 3 4], [5 6; 7 8], 'Size', [1 2], 'BorderSize', 1, 'BackgroundColor', 0);
ok48 = ishandle(h1) && isequal(M1, [1 2 0 5 6; 3 4 0 7 8]);
[h2, M2] = montage({uint8([1 2; 3 4]), uint8([5 6; 7 8])}, 'Size', [2 1]);
ok49 = ishandle(h2) && strcmp(class(M2), 'uint8') && isequal(double(M2), [1 2; 3 4; 5 6; 7 8]);
[h3, M3] = montage([1 2; 3 4], 5, 'Size', [1 2], 'BorderSize', 0, 'BackgroundColor', 9);
ok50 = isequal(M3, [1 2 5 9; 3 4 9 9]);
[h4, M4] = montage(2 * ones(2, 2), 3 * ones(2, 2));
ok51 = isequal(M4, [2 2 3 3; 2 2 3 3]);
I1 = [1 2; 3 4];
I2 = zeros(2, 2, 3);
I2(:, :, 1) = 5;
I2(:, :, 2) = 6;
I2(:, :, 3) = 7;
[h5, M5] = montage(I1, I2, 'Size', [1 2]);
ok52 = isequal(size(M5), [2 4 3]) && isequal(M5(:, :, 1), [1 2 5 5; 3 4 5 5]) && isequal(M5(:, :, 2), [1 2 6 6; 3 4 6 6]);
[h6, M6] = montage(uint8(5 * ones(1, 1, 3)), uint8(zeros(2, 2, 3)), 'Size', [1 2], 'BackgroundColor', [1 2 3]);
ok53 = isequal(size(M6), [2 4 3]) && double(M6(1, 2, 1)) == 1 && double(M6(1, 2, 2)) == 2 && double(M6(1, 2, 3)) == 3 && double(M6(1, 1, 1)) == 5;
fn = [tempname() '.png'];
imwrite(uint8([1 2; 3 4]), fn);
[h7, M7] = montage(fn);
ok54 = ishandle(h7) && isequal(double(M7), [1 2; 3 4]);
delete(fn);
ok55 = false;
try
  montage();
catch
  ok55 = true;
end
ok56 = false;
try
  montage(ones(2, 2), ones(2, 2), 'Size', [1 1]);
catch
  ok56 = true;
end
ok57 = false;
try
  montage(ones(2, 2), 'Size', [1.5 2]);
catch
  ok57 = true;
end
ok58 = false;
try
  montage(ones(2, 2), 'BorderSize', -1);
catch
  ok58 = true;
end
ok59 = false;
try
  montage(ones(2, 2), 'Size');
catch
  ok59 = true;
end
ok60 = false;
try
  montage({uint8([1 2]), uint16([1 2])});
catch
  ok60 = true;
end
ok61 = false;
try
  montage(ones(2, 2, 2));
catch
  ok61 = true;
end
close(gcf);
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46 ok47 ok48 ok49 ok50 ok51 ok52 ok53 ok54 ok55 ok56 ok57 ok58 ok59 ok60 ok61]);

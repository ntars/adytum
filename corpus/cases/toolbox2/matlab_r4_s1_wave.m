% R4 S-wave part 1: S02-S20, S35/S36/S38/S39/S40.
c = {10, 20, 30}; x = c(2);
ok1 = strcmp(class(x), 'cell') && iscell(x);
A = ones(2, 1, 3); B = squeeze(A);
ok2 = size(B, 1) == 2 && size(B, 2) == 3;
A2 = reshape(1:6, 1, 2, 3); B2 = squeeze(A2);
ok3 = size(B2, 1) == 2 && size(B2, 2) == 3;
S1 = sum(ones(0, 3), 1); S2 = sum(ones(0, 3), 2); Mm = mean(ones(0, 3), 1);
ok4 = size(S1, 1) == 1 && size(S1, 2) == 3 && size(S2, 1) == 0 && size(S2, 2) == 1 && size(Mm, 1) == 1 && size(Mm, 2) == 3 && isnan(Mm(1));
P2 = prod(ones(3, 0), 2);
ok5 = size(P2, 1) == 3 && size(P2, 2) == 1;
ok6 = mod(5, 0) == 5 && isnan(rem(5, 0)) && mod(-5, 0) == -5;
bx = bitshift(uint8(255), 1);
ok7 = strcmp(class(bx), 'uint8') && bx == 254;
by = bitshift(int8(100), 1);
ok8 = strcmp(class(by), 'int8') && by == 127;
ix = intmax('int8');
ok9 = strcmp(class(ix), 'int8') && ix + 1 == 127;
warning('W:r4', 'val=%d', 5); [wm, wid] = lastwarn;
ok10 = strcmp(wid, 'W:r4') && strcmp(wm, 'val=5');
ok11 = false;
try
  assert(false, 'bad=%d', 7);
catch e
  ok11 = strcmp(e.message, 'bad=7');
end
ok12 = strcmp(sprintf('%s', "abc"), 'abc') && strcmp(sprintf("%d", 5), '5');
r = 1;
switch 'ab'
  case 'ac', r = 0;
  otherwise, r = 1;
end
ok13 = r == 1;
r2 = 0;
switch 'beta'
  case {'alpha', 'beta'}, r2 = 1;
  otherwise, r2 = 0;
end
ok14 = r2 == 1;
qm = quantile([1 2; 3 4], 0.5);
ok15 = numel(qm) == 2 && qm(1) == 2 && qm(2) == 3;
ok16 = abs(normcdf(1) - 0.841344746068543) < 1e-14 && abs(norminv(0.975) - 1.959963984540054) < 1e-12 && normcdf(-Inf) == 0 && normcdf(Inf) == 1 && norminv(0) == -Inf && norminv(1) == Inf;
us = unique([3 1 3 2], 'stable');
ok17 = numel(us) == 3 && us(1) == 3 && us(2) == 1 && us(3) == 2;
[q, r3] = deconv([1 3 5 4], [1 2]);
ok18 = numel(r3) == 4 && norm(conv(q, [1 2]) + r3 - [1 3 5 4]) < 1e-12;
ff = filtfilt([0.5 0.5], 1, ones(1, 10));
ok19 = max(abs(ff - 1)) < 1e-12;
ok20 = isnan(interp1([0 1], [0 1], 2)) && interp1([0 1 2], [10 20 30], 1.4, 'nearest') == 20 && abs(interp1([0 1 2 3], [0 1 4 9], 1.5, 'spline') - 2.25) < 1e-12 && abs(interp1([0 1 2 3], [0 1 8 27], 1.5, 'spline') - 3.375) < 1e-12;
hv = rgb2hsv(uint8(reshape([255 0 0], 1, 1, 3)));
ok21 = abs(hv(1)) < 1e-12 && abs(hv(2) - 1) < 1e-12 && abs(hv(3) - 1) < 1e-12;
ok22 = immse(uint8([1 2]), uint8([1 3])) == 0.5 && immse(uint8([1 3]), uint8([1 2])) == 0.5 && immse(uint8([0 10]), uint8([0 12])) == 2;
ok23 = abs(psnr([1 2], [1 3]) - 3.010299956639812) < 1e-9 && abs(psnr(uint8([0 10]), uint8([0 9])) - 51.141103565318915) < 1e-9;
G = uint8([0 64; 128 255]);
imwrite(G, '/tmp/r4_g.png');
G2 = imread('/tmp/r4_g.png');
ok24 = strcmp(class(G2), 'uint8') && G2(2, 2) == 255;
ok25 = gammainc(Inf, 1) == 1 && gammainc(Inf, 0.5) == 1;
ok26 = false;
try
  reallog(-1);
catch
  ok26 = true;
end
ok27 = false;
try
  realsqrt(-4);
catch
  ok27 = true;
end
dt = detrend([10 20 30 50]);
ok28 = size(dt, 1) == 1 && size(dt, 2) == 4;
hr = rgb2hsv([1 0 0]);
ok29 = numel(hr) == 3 && abs(hr(1)) < 1e-12 && abs(hr(2) - 1) < 1e-12 && abs(hr(3) - 1) < 1e-12;
lr = rgb2lab([1 0 0]);
ok30 = numel(lr) == 3 && abs(lr(1) - 53.2408) < 1e-3;
ok31 = strcmp(string(true), 'true') && strcmp(string(1 + 2i), '1+2i');
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31]);

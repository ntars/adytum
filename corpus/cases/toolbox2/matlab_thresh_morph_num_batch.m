% otsuthresh, imreconstruct, nextprime, blackmanharris (analytic).
ok1 = abs(otsuthresh([1 1 2 2]) - 0.5) < 1e-12;
ok2 = abs(otsuthresh([2 2 4 4]) - 0.5) < 1e-12;
ok3 = abs(otsuthresh([0 1 1 0]) - 0.5) < 1e-12;
ok4 = abs(otsuthresh([1 0 0 1]) - 0.25) < 1e-12;
ok5 = abs(otsuthresh([1 1 0 0 0 0 1 1]) - 0.25) < 1e-12;
ok6 = abs(otsuthresh([1 1; 2 2]) - 0.5) < 1e-12;
ok7 = false;
try
  otsuthresh([1 -1 2]);
catch
  ok7 = true;
end

mask = [1 1 1 0; 1 0 1 0; 1 1 1 0; 0 0 0 1];
mk = zeros(4, 4);
mk(1, 1) = 1;
J4 = imreconstruct(mk, mask, 4);
ok8 = isequal(J4, [1 1 1 0; 1 0 1 0; 1 1 1 0; 0 0 0 0]);
J8 = imreconstruct(mk, mask, 8);
ok9 = isequal(J8, mask);
mask2 = [1 1 1; 1 1 1; 1 1 2];
mk1 = zeros(3, 3);
mk1(1, 1) = 1;
Jg = imreconstruct(mk1, mask2, 4);
ok10 = max(max(abs(Jg - ones(3, 3)))) < 1e-12;
mk2 = zeros(3, 3);
mk2(1, 1) = 1;
mk2(3, 3) = 1.5;
Jg2 = imreconstruct(mk2, mask2, 4);
Eg = ones(3, 3);
Eg(3, 3) = 1.5;
ok11 = max(max(abs(Jg2 - Eg))) < 1e-12;
L = imreconstruct(logical(mk), logical(mask), 4);
ok12 = islogical(L) && sum(L(:)) == 8;
ok13 = false;
try
  imreconstruct(2, ones(1, 2));
catch
  ok13 = true;
end

ok14 = nextprime(0) == 2 && nextprime(1) == 2 && nextprime(2) == 3 && nextprime(3) == 5;
ok15 = nextprime(4) == 5 && nextprime(14) == 17 && nextprime(24) == 29 && nextprime(100) == 101;
ok16 = nextprime(997) == 1009 && nextprime(-7) == 2;
M = nextprime([0 2; 10 20]);
ok17 = isequal(size(M), [2 2]) && isequal(M, [2 3; 11 23]);

w5 = blackmanharris(5);
ew5 = [0.00006; 0.21747; 1; 0.21747; 0.00006];
ok18 = isequal(size(w5), [5 1]) && max(abs(w5 - ew5)) < 1e-12;
wp = blackmanharris(8, 'periodic');
ok19 = abs(wp(1) - 0.00006) < 1e-12 && abs(wp(5) - 1) < 1e-12 && abs(sum(wp) - 2.87) < 1e-12;
ws = blackmanharris(8);
ok20 = abs(ws(1) - ws(8)) < 1e-12 && abs(ws(2) - ws(7)) < 1e-12 && abs(ws(4) - ws(5)) < 1e-12 && blackmanharris(1) == 1;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20]);

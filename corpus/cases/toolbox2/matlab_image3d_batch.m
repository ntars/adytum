% multithresh, medfilt3, imgaussfilt3, imhistmatch (analytic).
t1 = multithresh([1 1 2 2], 1);
ok1 = isequal(t1, 1.5);
t2 = multithresh([0 0 0 10 10 10 20 20 20], 2);
ok2 = isequal(t2, [5 15]) && isequal(size(t2), [1 2]);
ok3 = isequal(multithresh([0 0 0 0 10 10]), 5);
ok4 = isequal(multithresh([0 0; 10 10]), 5);

A3 = zeros(3, 3, 3);
A3(2, 2, 2) = 9;
ok5 = max(abs(medfilt3(A3)(:))) == 0;
C3 = reshape(1:27, 3, 3, 3);
ok6 = medfilt3(C3)(2, 2, 2) == 14;
E3 = ones(3, 3, 3) * 5;
ok7 = max(abs(medfilt3(E3)(:) - 5)) == 0;
A2 = [1 9 2; 8 3 7; 4 5 6];
ok8 = max(abs(medfilt3(A2)(:) - medfilt2(A2)(:))) == 0;
ok9 = max(abs(medfilt3(A3, [1 1 1])(:) - A3(:))) == 0;

G3 = ones(3, 3, 3) * 5;
ok10 = max(abs(imgaussfilt3(G3, 1)(:) - 5)) < 1e-12;
I3 = zeros(7, 7, 7);
I3(4, 4, 4) = 1;
J3 = imgaussfilt3(I3, 1);
ok11 = abs(sum(J3(:)) - 1) < 1e-12;
ok12 = abs(J3(4, 4, 4) - max(J3(:))) < 1e-15 && J3(4, 4, 4) > J3(4, 4, 3);
ok13 = abs(J3(4, 4, 3) - J3(4, 4, 5)) < 1e-12 && abs(J3(4, 3, 4) - J3(4, 5, 4)) < 1e-12 && abs(J3(3, 4, 4) - J3(5, 4, 4)) < 1e-12;
K3 = imgaussfilt3(I3, [1 1 2]);
ok14 = K3(4, 4, 5) > K3(5, 4, 4);
ok15 = max(abs(imgaussfilt3(ones(4, 4) * 3, 2)(:) - 3)) < 1e-12 && isequal(size(imgaussfilt3(ones(4, 4) * 3, 2)), [4 4]);

h1 = imhistmatch([3 1 2], [10 20 30]);
ok16 = isequal(h1, [30 10 20]);
ok17 = isequal(imhistmatch([0 1 2 3], [0 0 0 1]), [0 0 0 1]);
ok18 = isequal(imhistmatch([0 0 1 1], [0 1]), [0 0 1 1]);
h2 = imhistmatch([5 1 4 2 3], [10 20 30 40 50]);
ok19 = isequal(sort(h2(:)), [10; 20; 30; 40; 50]) && isequal(h2, [50 10 40 20 30]);
h3 = imhistmatch(reshape(1:4, 2, 2), [10 20 30 40]);
ok20 = isequal(h3, [10 30; 20 40]);
ok21 = isequal(imhistmatch([0 1 2 3], [10 20 30 40], 2), [10 10 30 30]);
h4 = imhistmatch(uint8([0 1 2 3]), uint8([10 20 30 40]));
ok22 = strcmp(class(h4), 'uint8') && isequal(double(h4), [10 20 30 40]);
ok23 = isequal(imhistmatch([0 1 2], [5 5 5]), [5 5 5]);

ok24 = false;
try
  multithresh([1 1 1], 1);
catch
  ok24 = true;
end
ok25 = false;
try
  multithresh([1 2 3], 0);
catch
  ok25 = true;
end
ok26 = false;
try
  medfilt3(A3, [2 3 3]);
catch
  ok26 = true;
end
ok27 = false;
try
  imgaussfilt3(A3, 0);
catch
  ok27 = true;
end
ok28 = false;
try
  imhistmatch([], [1 2]);
catch
  ok28 = true;
end
ok29 = false;
try
  imhistmatch([1 2 3], [1 2 3], 0);
catch
  ok29 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29]);

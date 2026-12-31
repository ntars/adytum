ok1 = abs(asinh(sinh(0.7)) - 0.7) < 1e-12 && abs(acosh(cosh(0.7)) - 0.7) < 1e-12;
ok2 = abs(atanh(tanh(0.4)) - 0.4) < 1e-12 && abs(acoth(1/tanh(0.4)) - 0.4) < 1e-12;
ok3 = abs(asec(1/cos(0.3)) - 0.3) < 1e-12 && abs(acsc(1/sin(0.3)) - 0.3) < 1e-12;
ok4 = abs(asech(1/cosh(0.4)) - 0.4) < 1e-12 && abs(acsch(1/sinh(0.4)) - 0.4) < 1e-12;
ok5 = erfcx(0) == 1;
ok6 = abs(erfinv(erf(0.3)) - 0.3) < 1e-12;
x = lsqminnorm([1 1; 1 1], [1; 1]);
ok7 = abs(x(1) - 0.5) < 1e-12 && abs(x(2) - 0.5) < 1e-12;
ok8 = max(max(abs(funm([0 1; -1 0], @exp) - expm([0 1; -1 0])))) < 1e-12;
X = zeros(2, 2, 2); Y = zeros(2, 2, 2); Z = zeros(2, 2, 2);
for i = 1:2
  for j = 1:2
    for k = 1:2
      X(i, j, k) = j; Y(i, j, k) = i; Z(i, j, k) = k;
    end
  end
end
q = interp3(X, Y, Z, X + Y + Z, 1.5, 1.5, 1.5);
ok9 = abs(q - 4.5) < 1e-12;
ok10 = numel(svds(magic(4), 2)) == 2;
try; qz([1 2;3 4]); catch; end
try; gsvd(eye(2)); catch; end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10]);

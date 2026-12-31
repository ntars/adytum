% qammod, qamdemod, pskmod, pskdemod (analytic).
y1 = qammod(0:3, 4, 'SymbolOrder', 'binary');
ok1 = max(abs(y1 - [-1-1i, -1+1i, 1-1i, 1+1i])) < 1e-12;
y2 = qammod(0:3, 4);
ok2 = max(abs(y2 - [-1-1i, -1+1i, 1+1i, 1-1i])) < 1e-12;

y3 = qammod([0 15], 16, 'SymbolOrder', 'binary');
ok3 = max(abs(y3 - [-3-3i, 3+3i])) < 1e-12;
ok4 = abs(mean(abs(qammod(0:15, 16)).^2) - 10) < 1e-12;
y5 = qammod(0:15, 16, 'UnitAveragePower', true);
ok5 = abs(mean(abs(y5).^2) - 1) < 1e-12;
y6 = qammod(0:3, 4, 'UnitAveragePower', true);
ok6 = max(abs(abs(y6) - 1)) < 1e-12;

yb = qammod([0 0 1 0], 4, 'InputType', 'bit', 'SymbolOrder', 'binary');
ok7 = isequal(size(yb), [2 1]) && max(abs(yb - [-1-1i; 1-1i])) < 1e-12;

s64 = 0:63;
ok8 = isequal(qamdemod(qammod(s64, 64, 'UnitAveragePower', true), 64, 'UnitAveragePower', true), s64);
bits = [0 1 1 0 1 0 1 1 0 0 0 1];
ybits = qammod(bits, 16, 'InputType', 'bit', 'UnitAveragePower', true, 'SymbolOrder', 'gray');
zbits = qamdemod(ybits, 16, 'UnitAveragePower', true, 'SymbolOrder', 'gray', 'OutputType', 'bit');
ok9 = isequal(size(zbits), [12 1]) && isequal(zbits(:).', bits);
yn = qammod(0:15, 16, 'UnitAveragePower', true) + 0.02 * exp(1i * 2 * pi * (0:15) / 7);
ok10 = isequal(qamdemod(yn, 16, 'UnitAveragePower', true), 0:15);
cm = qammod(reshape(0:3, 2, 2), 4);
ok11 = isequal(size(cm), [2 2]) && isequal(qamdemod(cm, 4), reshape(0:3, 2, 2));

p1 = pskmod(0:3, 4);
ok12 = max(abs(p1 - [1, 1i, -1, -1i])) < 1e-12;
p2 = pskmod(0:3, 4, 'PhaseOffset', pi / 4);
ok13 = max(abs(p2 - exp(1i * (pi / 4 + 2 * pi * (0:3) / 4)))) < 1e-12;
p3 = pskmod(0:3, 4, 'SymbolOrder', 'gray');
ok14 = max(abs(p3 - [1, 1i, -1i, -1])) < 1e-12;
pb = pskmod([0 0 0 1 1 1], 8, 'InputType', 'bit');
ok15 = isequal(size(pb), [2 1]) && max(abs(pb - [1; exp(1i * 7 * pi / 4)])) < 1e-12;

ok16 = isequal(pskdemod(pskmod(0:7, 8, 'PhaseOffset', 0.3), 8, 'PhaseOffset', 0.3), 0:7);
s16 = 0:15;
ok17 = isequal(pskdemod(pskmod(s16, 16, 'SymbolOrder', 'gray', 'PhaseOffset', -0.2), 16, 'SymbolOrder', 'gray', 'PhaseOffset', -0.2), s16);
zb = pskdemod(pskmod(bits, 16, 'InputType', 'bit', 'SymbolOrder', 'gray'), 16, 'SymbolOrder', 'gray', 'OutputType', 'bit');
ok18 = isequal(zb(:).', bits);
pn = pskmod(0:7, 8) + 0.01 * exp(1i * 2 * pi * (0:7) / 5);
ok19 = isequal(pskdemod(pn, 8), 0:7);

ok20 = false;
try
  qammod(0, 8);
catch
  ok20 = true;
end
ok21 = false;
try
  pskmod(0, 6, 'InputType', 'bit');
catch
  ok21 = true;
end
ok22 = false;
try
  pskmod(4, 4);
catch
  ok22 = true;
end
ok23 = false;
try
  qamdemod(0, 4, 'Bogus', 1);
catch
  ok23 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23]);

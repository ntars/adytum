E = expm([0 1; 0 0]);
y = filtfilt([0.5 0.5], 1, [1 2 3 4]);
L = legendre(2, [0 1]);
result = [E(1, 2), E(2, 2), y(1), y(4), L(1, 1), L(1, 2)];

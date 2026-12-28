x = sin(2*pi*(0:63)/8);
Y = abs(fft(x));
result = find(Y == max(Y)) - 1;

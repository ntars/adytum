x = sin(2 * pi * (0:63) / 16);
S = stft(x, 16, 8);
P = spectrogram(x, 16, 8);
[c, l] = wavedec([1 2 3 4 5 6 7 8], 2);
X = [1 2; 3 7; 4 5];
p = anova2(X);
result = [size(S, 1), size(S, 2), size(P, 2), numel(c), l(1), l(2), l(3), round(p(1) * 1e4) / 1e4, round(p(2) * 1e4) / 1e4];

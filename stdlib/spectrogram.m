function P = spectrogram(x, win, hop)
% SPECTROGRAM  Power spectral density from the short-time Fourier transform.
if nargin < 2
  win = 32;
end
if nargin < 3
  hop = max(1, floor(win / 2));
end
S = stft(x, win, hop);
P = abs(S) .^ 2;
end

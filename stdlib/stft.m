function S = stft(x, win, hop)
% STFT  Short-time Fourier transform (Hann window, 50% overlap by default).
x = x(:);
if nargin < 2
  win = 32;
end
if nargin < 3
  hop = max(1, floor(win / 2));
end
w = 0.54 - 0.46 * cos(2 * pi * (0:win - 1) / (win - 1));
n = numel(x);
frames = 1 + floor((n - win) / hop);
if frames < 1
  S = zeros(win, 1);
  return;
end
S = zeros(win, frames);
for k = 1:frames
  seg = x((k - 1) * hop + (1:win)) .* w;
  S(:, k) = fft(seg).';
end
end

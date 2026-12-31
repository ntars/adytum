function soundsc(y, fs)
% SOUNDSC  Scale audio to full range and play (headless no-op device).
if nargin < 2, fs = 8192; end
m = max(abs(y(:)));
if m > 0
    y = y / m;
end
sound(y, fs);
end

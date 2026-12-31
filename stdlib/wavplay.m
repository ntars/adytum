function wavplay(y, fs)
% WAVPLAY  Legacy alias for sound.
if nargin < 2, fs = 8000; end
sound(y, fs);
end

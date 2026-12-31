function sound(y, fs)
% SOUND  Audio playback (headless runtime: validate input, no audio device).
if nargin < 2
    fs = 8192;
end
if ~isnumeric(y) || ~isscalar(fs) || fs <= 0
    error('Adytum:InvalidArgument', 'sound: expected numeric y and positive fs');
end
% No audio device in 1.x headless builds; computation is a no-op.
end

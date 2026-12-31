function w = window(name, n)
% WINDOW  Window function by name or handle.
if ischar(name) || isstring(name)
    nm = lower(char(name));
    if strcmp(nm, 'hann') || strcmp(nm, 'hanning')
        w = hann(n);
    elseif strcmp(nm, 'hamming')
        w = hamming(n);
    elseif strcmp(nm, 'blackman')
        w = blackman(n);
    elseif strcmp(nm, 'kaiser')
        w = kaiser(n);
    elseif strcmp(nm, 'rectwin') || strcmp(nm, 'rectangular') || strcmp(nm, 'boxcar')
        w = rectwin(n);
    elseif strcmp(nm, 'bartlett')
        w = bartlett(n);
    elseif strcmp(nm, 'triang')
        w = triang(n);
    elseif strcmp(nm, 'bohman')
        w = bohman(n);
    elseif strcmp(nm, 'gausswin')
        w = gausswin(n);
    elseif strcmp(nm, 'tukeywin')
        w = tukeywin(n);
    else
        error('Adytum:InvalidArgument', 'window: unknown window name');
    end
else
    w = name(n);
end
end

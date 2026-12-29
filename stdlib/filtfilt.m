function y = filtfilt(b, a, x)
% FILTFILT  Zero-phase forward-backward filtering.
y = filter(b, a, x);
y = fliplr(filter(b, a, fliplr(y)));
end

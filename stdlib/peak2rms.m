function r = peak2rms(x)
% PEAK2RMS  Ratio of peak magnitude to RMS value.
x = x(:);
v = rms(x);
if v == 0
    r = 0;
else
    r = max(abs(x)) / v;
end
end

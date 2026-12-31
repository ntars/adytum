function p = psnr(A, ref, peak)
% PSNR  Peak signal-to-noise ratio with class-dependent default peak.
if nargin < 3 || isempty(peak)
    cls = class(A);
    if strcmp(cls, 'uint8')
        peak = 255;
    elseif strcmp(cls, 'uint16')
        peak = 65535;
    elseif strcmp(cls, 'int16')
        peak = 32767;
    else
        peak = 1;
    end
end
Ad = double(A);
Rd = double(ref);
mse = mean((Ad(:) - Rd(:)).^2);
if mse == 0
    p = Inf;
else
    p = 10 * log10(peak^2 / mse);
end
end

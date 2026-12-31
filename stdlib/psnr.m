function p = psnr(A, ref, peak)
% PSNR  Peak signal-to-noise ratio.
if nargin < 3 || isempty(peak)
    peak = max(1, max([A(:); ref(:)]));
end
mse = immse(A, ref);
if mse == 0
    p = Inf;
else
    p = 10 * log10(peak^2 / mse);
end
end

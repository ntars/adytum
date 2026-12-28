function r = rms(x)
% RMS  Root mean square of a vector.
r = sqrt(mean(x .* x));
end

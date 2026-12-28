function y = rms(x)
% RMS  Root mean square of the elements of x.
y = sqrt(mean(x(:) .* x(:)));
end

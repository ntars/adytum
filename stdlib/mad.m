function y = mad(x)
% MAD  Mean absolute deviation from the mean.
y = mean(abs(x(:) - mean(x(:))));
end

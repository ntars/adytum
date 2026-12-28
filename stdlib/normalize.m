function y = normalize(x)
% NORMALIZE  Center and scale data to zero mean and unit standard deviation
% (NaN when the spread is zero).
mu = mean(x(:));
sd = std(x(:));
if sd == 0
    y = zeros(size(x)) + NaN;
else
    y = (x - mu) ./ sd;
end
end

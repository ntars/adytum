function y = rmsval(x)
% RMSVAL  Root mean square of a vector.
y = sqrt(mean(x(:) .^ 2));
end

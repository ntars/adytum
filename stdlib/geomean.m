function y = geomean(x)
% GEOMEAN  Geometric mean.
y = exp(mean(log(x(:))));
end

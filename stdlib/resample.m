function y = resample(x, p, q)
% RESAMPLE  Linear-interpolation resampling by p / q.
x = x(:).';
n = numel(x);
m = ceil(n * p / q);
xi = (0:m - 1) * q / p + 1;
y = interp1(1:n, x, xi, 'linear');
end

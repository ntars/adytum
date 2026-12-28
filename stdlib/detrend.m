function y = detrend(x)
% DETREND  Remove a least-squares linear trend from x.
n = numel(x);
t = (1:n)';
A = [t, ones(n, 1)];
coef = A \ x(:);
y = x(:) - A * coef;
end

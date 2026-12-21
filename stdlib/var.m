function y = var(x)
n = numel(x);
m = mean(x);
y = sum((x(:) - m).^2) / (n - 1);
end

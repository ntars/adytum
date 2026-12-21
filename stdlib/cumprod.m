function y = cumprod(x)
y = zeros(size(x));
acc = 1;
for k = 1:numel(x)
  acc = acc * x(k);
  y(k) = acc;
end
end

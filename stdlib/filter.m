function y = filter(b, a, x)
% Direct-form IIR filter: y(n) = sum b(k)x(n-k) - sum a(k)y(n-k)
n = numel(x);
y = zeros(1, n);
nb = numel(b); na = numel(a);
for n = 1:numel(x)
  acc = 0;
  for k = 1:nb
    if n-k+1 >= 1
      acc = acc + b(k) * x(n-k+1);
    end
  end
  for k = 2:na
    if n-k+1 >= 1
      acc = acc - a(k) * y(n-k+1);
    end
  end
  y(n) = acc / a(1);
end
end

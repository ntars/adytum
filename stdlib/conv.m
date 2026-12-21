function y = conv(a, b)
na = numel(a); nb = numel(b);
y = zeros(1, na + nb - 1);
for i = 1:na
  for j = 1:nb
    y(i+j-1) = y(i+j-1) + a(i)*b(j);
  end
end
end

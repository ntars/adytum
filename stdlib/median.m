function y = median(x)
v = sort(x(:));
n = numel(v);
if mod(n, 2) == 1
  y = v((n+1)/2);
else
  y = (v(n/2) + v(n/2+1)) / 2;
end
end

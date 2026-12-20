s = 0;
k = 0;
while true
  k = k + 1;
  if k > 10
    break;
  end
  if mod(k, 2) == 0
    continue;
  end
  s = s + k;
end
result = s;

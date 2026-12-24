% while loops with break and continue.
n = 5;
s = 0;
while n > 0
  s = s + n;
  n = n - 1;
end
while true
  break;
end
for k = 1:10
  if mod(k, 2) == 0
    continue;
  end
end

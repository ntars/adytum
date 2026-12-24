% Self-authored case: break/continue in for/while loops, including nesting.
s = 0;
for k = 1:10
  if k == 5
    continue;
  end
  if k == 8
    break;
  end
  s = s + k;
end
w = 0;
k = 0;
while k < 10
  k = k + 1;
  if mod(k, 2) == 0
    continue;
  end
  w = w + k;
end
n = 0;
for a = 1:3
  for b = 1:3
    if b == 2
      break;
    end
    n = n + 1;
  end
end
result = [s, w, n];

% Parenthesized conditions and function calls in control flow.
x = 0;
while (x < 10)
  x = x + 1;
end
for k = 1:5
  if (mod(k, 2) == 0)
    disp(k);
  end
end

% Nested control flow.
for i = 1:3
  for j = 1:3
    if i == j
      A(i, j) = 1;
    else
      A(i, j) = 0;
    end
  end
end

a = [1 2 3; 4 5 6];
b = [2 2 2; 3 3 3];
for k = 1:5
  y = array_score(a, b);
end
result = y;
disp(result);
function y = array_score(a, b)
  y = sum(a .* b);
end

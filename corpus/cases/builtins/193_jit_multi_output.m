for k = 1:5
  [q, r] = divmod(17, 5);
end
result = [q, r];
disp(result);
function [q, r] = divmod(a, b)
  q = floor(a / b);
  r = a - q * b;
end

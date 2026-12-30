f = @nlcon2;
[c, ceq] = f([1; 2]);
result = [c, double(isempty(ceq))];
function [c, ceq] = nlcon2(x)
  c = 1 - x(1) * x(2);
  ceq = [];
end

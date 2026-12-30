[x, fv, ef] = fmincon(@(x) x(1)^2 + x(2)^2, [0.2; 0.2], [], [], [], [], [], [], @nlcon);
result = [round(x(1)*1e6)/1e6, round(x(2)*1e6)/1e6, round(x(1)*x(2)*1e6)/1e6, double(ef == 1)];
function [c, ceq] = nlcon(x)
  c = 1 - x(1) * x(2);
  ceq = [];
end

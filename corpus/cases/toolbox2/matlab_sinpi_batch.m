ok1 = sinpi(1) == 0 && abs(sinpi(0.5) - 1) < 1e-12;
ok2 = cospi(1) == -1 && abs(cospi(0.5)) < 1e-12;
ok3 = abs(tanpi(0.25) - 1) < 1e-12;
ok4 = realpow(-2, 2) == 4;
% realpow errors when the result would be complex (R8 S20)
e4 = false;
try
  realpow(-2, 0.5);
catch
  e4 = true;
end
result = double([ok1 ok2 ok3 ok4 e4]);

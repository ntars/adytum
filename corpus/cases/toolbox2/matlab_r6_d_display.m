% R6 D wave display/diagnostics (D02; D01/D03 are CLI-level and covered by r6_regression).
out = evalc('x=eval(''1+2'');');
ok1 = isempty(out);
out2 = evalc('eval(''1+2'')');
ok2 = contains(out2, '3');
result = double([ok1 ok2]);

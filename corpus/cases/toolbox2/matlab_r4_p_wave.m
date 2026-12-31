% R4 P-wave regression: P01 switch/otherwise + for/break, P02/E17 integral infinite limits, S01 short-circuit assignment.
s = 0;
switch 1
  otherwise
    s = 1;
end
for i = 1:3
  if i == 2
    break;
  end
  s = s + 10;
end
ok1 = (s == 11);
q1 = integral(@(x) exp(-x), 0, Inf);
ok2 = abs(q1 - 1) < 1e-6;
q2 = integral(@(x) exp(-x.^2), -Inf, Inf);
ok3 = abs(q2 - sqrt(pi)) < 1e-6;
a = false; r = 7; r = a && true;
ok4 = (r == 0);
result = double([ok1 ok2 ok3 ok4]);

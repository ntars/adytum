S = stepinfo(tf(1, [1 1]));
ok1 = abs(S.RiseTime - 2.2) < 0.2;
ok2 = abs(S.Overshoot) < 1e-9 && abs(S.Peak - 1) < 1e-3;
ok3 = abs(S.SteadyStateValue - 1) < 1e-3;
ok4 = S.SettlingTime > 3 && S.SettlingTime < 5;
result = double([ok1 ok2 ok3 ok4]);

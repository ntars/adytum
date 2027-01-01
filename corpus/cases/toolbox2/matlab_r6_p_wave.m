% R6 P wave: gcd/lcm vector and matrix inputs (P01).
g1 = gcd([12 18 24], 6);
l1 = lcm([4 6 8], 2);
g2 = gcd([12 18; 20 30], 6);
ok1 = isequal(g1, [6 6 6]);
ok2 = isequal(l1, [4 6 8]);
ok3 = isequal(g2, [6 6; 2 6]);
result = double([ok1 ok2 ok3]);

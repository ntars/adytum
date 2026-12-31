% R5 S wave: classdef property validation syntax (S01).
classdef R5PropP
  properties
    x (1,1) double {mustBePositive} = 5
  end
end
p = R5PropP();
ok1 = p.x == 5;
caught = false;
try
  p.x = -2;
catch
  caught = true;
end
ok2 = caught;
q = R5PropP();
q.x = 7;
ok3 = q.x == 7;
caught2 = false;
try
  q.x = [1 2];
catch
  caught2 = true;
end
ok4 = caught2;
result = [ok1 ok2 ok3 ok4];

% R5 S wave: class super calls, inputname, eval/evalin, warnings, persistents.
fid = fopen('/tmp/R5PA.m', 'w');
fprintf(fid, 'classdef R5PA\n  methods\n    function r=who(obj)\n      r=''parent'';\n    end\n  end\nend\n');
fclose(fid);
fid = fopen('/tmp/R5PB.m', 'w');
fprintf(fid, 'classdef R5PB < R5PA\n  methods\n    function r=who(obj)\n      r=[who@R5PA(obj) ''-child''];\n    end\n  end\nend\n');
fclose(fid);
addpath('/tmp');
bp = R5PB();
ok1 = strcmp(bp.who(), 'parent-child');
xv = 42;
ok2 = strcmp(r5_show(xv), 'xv') && isempty(r5_show(7));
caught = false;
try
  eval('error(''X:x'',''bad'')');
catch e
  caught = true;
end
ok3 = caught;
qv = 5;
ok4 = evalin('caller', 'qv') == 5;
ok5 = r5_evbase() == 11;
warning('off', 'all');
warning('W:a', 'one');
[m1, id1] = lastwarn();
[m2, id2] = lastwarn();
ok6 = strcmp(m1, 'one') && isempty(m2);
st = warning('query', 'W:x');
ok7 = strcmp(st.state, 'off');
warning('on', 'all');
c1 = r5_counter();
c2 = r5_counter();
clear r5_counter
ok8 = c1 == 1 && c2 == 2 && r5_counter() == 1;
result = [ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8];

function r = r5_show(a)
  r = inputname(1);
end
function v = r5_evbase()
  assignin('base', 'R5BV', 11);
  v = evalin('base', 'R5BV');
end
function r = r5_counter()
  persistent n
  if isempty(n), n = 0; end
  n = n + 1;
  r = n;
end

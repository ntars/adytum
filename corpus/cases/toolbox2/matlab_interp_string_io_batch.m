% interp1q/matches/sprintfc/what (analytic).
v1 = interp1q([0; 1; 2], [0; 10; 20], [0.5; 1.5]);
ok1 = isequal(v1, [5; 15]);
v2 = interp1q([0; 1; 2], [2; 4; 6], [-1; 0; 1; 2; 3]);
ok2 = isnan(v2(1)) && isnan(v2(5)) && isequal(v2(2:4)', [2; 4; 6]);
Y = [0 0; 1 10; 2 20];
v3 = interp1q([0; 1; 2], Y, [0.5; 1.5]);
ok3 = isequal(v3, [0.5 5; 1.5 15]);
ok4 = isnan(interp1q([0; 1; 2], [1; 2; 3], NaN));
ok5 = false;
try
  interp1q([0; 2; 1], [1; 2; 3], 1);
catch
  ok5 = true;
end
ok6 = false;
try
  interp1q([0 1 2], [1 2 3], 1);
catch
  ok6 = true;
end
ok7 = false;
try
  interp1q([0; 1; 2], [1; 2; 3], [1 2]);
catch
  ok7 = true;
end

ok8 = matches('abc', 'abc') && ~matches('abc', 'ab');
[tf9, loc9] = matches('abc', {'x', 'abc', 'y'});
ok9 = tf9 && loc9 == 2;
c = {'a', 'bc', 'abc', 'xyz'};
m10 = matches(c, {'abc', 'bc'});
[tf10, loc10] = matches(c, {'abc', 'bc'});
ok10 = isequal(m10, logical([0 1 1 0])) && isequal(loc10, [0 2 1 0]);
s = string({'a', 'bc', 'xyz'});
m11 = matches(s, {'bc', 'xyz'});
ok11 = isequal(m11, logical([0 1 1])) && strcmp(class(m11), 'logical');
ok12 = matches('', '') && ~matches('abc', {});
ok13 = false;
try
  matches(123, '1');
catch
  ok13 = true;
end

sc14 = sprintfc('%d', [1 2; 3 4]);
ok14 = iscell(sc14) && isequal(sc14, {'1', '2'; '3', '4'});
ok15 = isequal(sprintfc('%.2f', [1.5 2.25]), {'1.50', '2.25'});
ok16 = isequal(sprintfc('%d', [7]), {'7'}) && isequal(sprintfc('%s', {'a', 'b'}), {'a', 'b'});
ok17 = false;
try
  sprintfc(3, 1);
catch
  ok17 = true;
end

td = tempname();
mkdir(td);
f1 = fopen(fullfile(td, 'beta.m'), 'w');
fclose(f1);
f2 = fopen(fullfile(td, 'alpha.m'), 'w');
fclose(f2);
f3 = fopen(fullfile(td, 'data.mat'), 'w');
fclose(f3);
f4 = fopen(fullfile(td, 'live.mlx'), 'w');
fclose(f4);
f5 = fopen(fullfile(td, 'proto.p'), 'w');
fclose(f5);
mkdir(fullfile(td, 'sub.m'));
w = what(td);
ok18 = strcmp(w.path, td);
ok19 = isequal(w.m, {'alpha.m', 'beta.m'});
ok20 = isequal(w.mat, {'data.mat'}) && isequal(w.mlx, {'live.mlx'}) && isequal(w.p, {'proto.p'});
ok21 = isempty(w.slx) && isempty(w.mdl) && isempty(w.mlapp) && iscell(w.slx);
w0 = what();
ok22 = strcmp(w0.path, pwd) && iscell(w0.m) && isfield(w0, 'mat');
ok23 = false;
try
  what(fullfile(td, 'missing'));
catch
  ok23 = true;
end
rmdir(td, 's');
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23]);

% try / catch with and without an exception variable.
try
  x = 1;
catch ME
  x = 0;
end
try
  y = 2;
catch
  y = 0;
end
try, z = 3; catch err, z = 0; end

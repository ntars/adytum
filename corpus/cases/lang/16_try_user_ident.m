try
  error('myid:part', 'boom %d', 3);
catch ME
  result = ME.identifier;
end

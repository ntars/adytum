fid=fopen('/tmp/AdytumNoCtor.m','w');
fprintf(fid, 'classdef AdytumNoCtor\n  properties\n    x = 7;\n  end\nend\n');
fclose(fid);
addpath('/tmp');
try
  p = AdytumNoCtor(4);
  result = 0;
catch ME
  result = double(strcmp(ME.identifier, 'Adytum:TooManyInputs'));
end

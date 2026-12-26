fid=fopen('/tmp/adytum_lang_35_pt.m','w');
fprintf(fid, 'classdef pt\n  properties\n    x = 7;\n  end\nend\n');
fclose(fid);
addpath('/tmp');
try
  p = pt(4);
  result = 0;
catch ME
  result = double(strcmp(ME.identifier, 'Adytum:TooManyInputs'));
end

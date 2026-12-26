fid=fopen('/tmp/AdytumEnumEq.m','w');
fprintf(fid, 'classdef AdytumEnumEq < handle\n  enumeration\n    Red\n    Blue\n  end\nend\n');
fclose(fid);
addpath('/tmp');
result=[double(isequal(AdytumEnumEq.Red,AdytumEnumEq.Red)), double(isequal(AdytumEnumEq.Red,AdytumEnumEq.Blue))];

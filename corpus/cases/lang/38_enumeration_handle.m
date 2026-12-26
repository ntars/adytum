fid=fopen('/tmp/AdytumEnumState.m','w');
fprintf(fid, 'classdef AdytumEnumState < handle\n  enumeration\n    On\n    Off\n  end\nend\n');
fclose(fid);
addpath('/tmp');
s=AdytumEnumState.On; result=[double(s.Name(1)=='O'), double(isa(s,'AdytumEnumState'))];

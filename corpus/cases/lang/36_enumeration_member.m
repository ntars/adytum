fid=fopen('/tmp/AdytumEnumColor.m','w');
fprintf(fid, 'classdef AdytumEnumColor\n  enumeration\n    Red\n    Green\n    Blue\n  end\nend\n');
fclose(fid);
addpath('/tmp');
c=AdytumEnumColor.Green; result=[double(strcmp(class(c),'AdytumEnumColor')), double(isa(c,'AdytumEnumColor')), double(strcmp(c.Name,'Green'))];

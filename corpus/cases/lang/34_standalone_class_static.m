fid=fopen('/tmp/AdytumStaticPt.m','w');
fprintf(fid, 'classdef AdytumStaticPt\n  properties\n    x = 7;\n  end\n  methods (Static)\n    function y = add(a, b)\n      y = a + b;\n    end\n  end\nend\n');
fclose(fid);
addpath('/tmp');
result = AdytumStaticPt.add(2, 3);

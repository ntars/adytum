fid=fopen('/tmp/adytum_lang_34_pt.m','w');
fprintf(fid, 'classdef pt\n  properties\n    x = 7;\n  end\n  methods (Static)\n    function y = add(a, b)\n      y = a + b;\n    end\n  end\nend\n');
fclose(fid);
addpath('/tmp');
result = pt.add(2, 3);

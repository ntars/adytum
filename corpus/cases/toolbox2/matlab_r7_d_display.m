% R7 D wave display: char matrix rows and mat2str Inf casing.
out = evalc('disp([''ab'';''cd''])');
ok1 = strcmp(out, sprintf('ab\ncd\n'));
ok2 = strcmp(mat2str([1 Inf]), '[1 Inf]') && strcmp(mat2str([-Inf 2]), '[-Inf 2]');
ok3 = strcmp(evalc('disp([''abc'';''def''])'), sprintf('abc\ndef\n'));
result = double([ok1 ok2 ok3]);

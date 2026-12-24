% Self-authored case: sprintf vector recycling and mat2cell.
a = sprintf('%d', [1 2 3]);
b = sprintf('%d\n', [1 2 3]);
c = sprintf('%d,%d', [1 2 3 4]);
d = mat2cell([1 2 3 4], 1, [2 2]);
e = mat2cell([1 2 3 4], [1 3]);
f = mat2cell([1 2; 3 4; 5 6], [2 1], [1 1]);
result = [strcmp(a, '123'), strcmp(b, sprintf('1\n2\n3\n')), strcmp(c, '1,23,4'), ...
          numel(d), numel(d{1}), numel(d{2}), ...
          numel(e), e{1}, e{2}(2), size(f, 1), size(f, 2), f{2, 2}];

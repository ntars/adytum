a = [1 2 3 4];
b = [3 4 5];
result = [numel(intersect(a, b)), numel(union(a, b)), numel(setdiff(a, b)), numel(setxor(a, b)), double(ismember(3, a))];

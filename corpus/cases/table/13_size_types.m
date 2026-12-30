T = table('Size', [2 3], 'VariableTypes', {'double', 'logical', 'string'}, 'VariableNames', {'x', 'y', 'z'});
result = [height(T), width(T), double(T.y(2)), strlength(T.z(1))];

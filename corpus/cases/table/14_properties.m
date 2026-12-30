T = table([1;2], [3;4], 'VariableNames', {'x', 'y'});
T.Properties.VariableNames = {'a', 'b'};
T.Properties.VariableNames{2} = 'y2';
T.Properties.RowNames = {'r1', 'r2'};
S = T(T.a>1, :);
result = [numel(T.Properties.VariableNames), T.a(2), T.y2(1), double(strcmp(T.Properties.RowNames{2}, 'r2')), double(istable(S)), height(S), double(strcmp(S.Properties.RowNames{1}, 'r2')), double(isequal(size(T), [2 2]))];

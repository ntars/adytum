T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'}); S = table2struct(T); C = table2cell(T); result = [S(1).A, C{2, 2}, height(T), width(T)];

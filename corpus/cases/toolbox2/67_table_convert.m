T = table('A', [1; 2], 'B', [3; 4]); S = table2struct(T); C = table2cell(T); result = [S(1).A, C{2, 2}, height(T), width(T)];

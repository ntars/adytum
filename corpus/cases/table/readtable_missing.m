T = readtable('corpus/cases/table/missing.csv');
result = [T.a(1), double(isnan(T.a(2))), T.b(1), T.b(2), double(isnan(T.a(2))), double(isnan(T.b(1)))];

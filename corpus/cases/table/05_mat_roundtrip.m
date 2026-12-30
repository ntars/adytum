t = table([1;2], [3;4], 'VariableNames', {'A', 'B'});
save('/tmp/adytum_table_05.mat', 't');
clear t
load('/tmp/adytum_table_05.mat');
result = [t.A', t.B'];

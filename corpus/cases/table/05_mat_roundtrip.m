t = table('A', [1;2], 'B', [3;4]);
save('/tmp/adytum_table_05.mat', 't');
clear t
load('/tmp/adytum_table_05.mat');
result = [t.A', t.B'];

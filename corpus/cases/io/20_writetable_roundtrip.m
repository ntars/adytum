T = table([1; 2], [3; 4], 'VariableNames', {'x', 'y'});
writetable(T, '/tmp/adytum_io_20.csv');
U = readtable('/tmp/adytum_io_20.csv');
result = [U.x', U.y'];

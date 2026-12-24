T = table('x', [1; 2], 'y', [3; 4]);
writetable(T, '/tmp/adytum_io_20.csv');
U = readtable('/tmp/adytum_io_20.csv');
result = [U.x', U.y'];

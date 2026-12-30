xlswrite('/tmp/adytum_xlswrite_rt.xlsx', [1 2; 3 4]);
num = xlsread('/tmp/adytum_xlswrite_rt.xlsx');
result = [num(1, 1), num(1, 2), num(2, 1), num(2, 2)];

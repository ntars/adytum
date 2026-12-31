ok1 = typecast(uint16(258), 'int16') == 258;
ok2 = typecast(single(1), 'int32') == 1065353216;
ok3 = typecast(int32(1065353216), 'single') == 1;
ok4 = max(abs(typecast(uint8([1 2]), 'int8') - [1 2])) == 0;
ok5 = typecast(typecast(double(1), 'uint64'), 'double') == 1;
result = double([ok1 ok2 ok3 ok4 ok5]);

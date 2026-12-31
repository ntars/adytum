ok1 = isequal(isalpha('aZ1'), logical([1 1 0]));
ok2 = isequal(isalnum('a1!'), logical([1 1 0]));
ok3 = isequal(ispunct('!A'), logical([1 0]));
ok4 = isequal(isupper('aZ'), logical([0 1]));
ok5 = isequal(islower('aZ'), logical([1 0]));
ok6 = isdir('/tmp') && ~isdir('/nonexistent_xyz_123');
result = double([ok1 ok2 ok3 ok4 ok5 ok6]);

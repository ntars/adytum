ok1 = isdatetime(datetime('2026-12-31')) && ~isdatetime(1);
ok2 = isduration(duration(1)) && ~isduration(1);
ok3 = strcmp(validatestring('app', {'apple', 'banana'}), 'apple');
ok4 = strcmp(validatestring('BAN', {'apple', 'banana'}), 'banana');
result = double([ok1 ok2 ok3 ok4]);

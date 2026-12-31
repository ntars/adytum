ok1 = weekday(datenum(2026, 12, 31)) == 5;
ok2 = numel(newline()) == 1 && double(newline()) == 10;
C = calendar(2026, 12);
ok3 = size(C, 1) == 6 && size(C, 2) == 7 && sum(sum(C == 31)) == 1 && sum(sum(C == 1)) == 1;
ok4 = yeardays(2024) == 366 && yeardays(2025) == 365;
ok5 = weekday('2026-12-31') == 5;
result = double([ok1 ok2 ok3 ok4 ok5]);

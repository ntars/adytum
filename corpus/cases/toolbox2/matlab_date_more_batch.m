ok1 = quarter('2026-12-31') == 4 && quarter('2026-01-15') == 1;
ok2 = ~isweekend(datetime('2026-12-31')) && isweekend(datetime('2026-12-26'));
ok3 = week('2026-12-31') == 53 && week('2026-01-01') == 1;
ok4 = quarter(datenum(2026, 12, 31)) == 4;
result = double([ok1 ok2 ok3 ok4]);

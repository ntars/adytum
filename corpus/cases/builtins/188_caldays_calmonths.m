t = datetime('2026-01-31');
t1 = t + calmonths(1);
t2 = t + caldays(1);
t3 = datetime('2024-02-29') + calyears(1);
t4 = t - caldays(1);
result = [t1.Year t1.Month t1.Day t2.Month t2.Day t3.Year t3.Month t3.Day t4.Day];

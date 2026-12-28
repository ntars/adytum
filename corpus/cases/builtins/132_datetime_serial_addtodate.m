n = datenum(2026, 1, 2, 3, 4, 5);
d = datetime(n);
d2 = addtodate(datetime('2026-01-31'), 1, 'month');
d3 = addtodate(d, -2, 'hour');
result = [d.Year, d.Month, d.Day, d.Hour, d.Minute, d.Second, ...
    d2.Year, d2.Month, d2.Day, d3.Hour, d3.Minute];

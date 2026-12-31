d = datetime('2026-01-02 03:04:05');
d2 = datetime('2026-01-02', 'Format', 'yyyy/MM/dd');
result = double([strcmp(datestr(d), '2026-01-02 03:04:05'), strcmp(datestr(d2), '2026/01/02'), strcmp(d.Format, 'dd-MMM-uuuu HH:mm:ss')]);

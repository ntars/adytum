d = datetime('2026-01-01', 'TimeZone', 'UTC');
result = [d.Year, double(strcmp(d.TimeZone, 'UTC'))];

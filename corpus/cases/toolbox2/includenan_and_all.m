a = mean([1 NaN; 3 5], 'omitnan');
b = mean([1 NaN; 3 5], 2, 'omitnan');
result = [a(1), a(2), b(1), b(2), double(isnan(mean([1 NaN 3], 'includenan'))), sum([1 NaN; 3 5], 'all', 'omitnan')];

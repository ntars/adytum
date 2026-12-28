function n = exceltime(d)
% EXCELTIME  Excel serial date number (days since 1899-12-30).
n = datenum(d) - datenum('1899-12-30');
end

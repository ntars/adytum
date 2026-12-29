f = [tempname() '.xlsx'];
xlsxwrite(f, [1 2; 3 4]);
s = sheetnames(f);
C = readcell(f);
result = [numel(s), double(strcmp(s{1}, 'Sheet1')), size(C, 1), size(C, 2), C{2, 2}];

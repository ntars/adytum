function C = readcell(file, varargin)
% READCELL  Read an .xlsx spreadsheet into a cell array of numbers.
%   C = readcell('data.xlsx') uses the first worksheet.
M = xlsxread(file);
C = num2cell(M);
end

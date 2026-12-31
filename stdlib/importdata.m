function A = importdata(filename, delim, header)
% IMPORTDATA  Read numeric data from a text/CSV file.
fid = fopen(filename, 'r');
line = fgetl(fid);
fclose(fid);
if ischar(line) && ~isempty(strfind(line, ';'))
    M = dlmread(filename, ';');
elseif ischar(line) && ~isempty(strfind(line, sprintf('\t')))
    M = dlmread(filename, '\t');
else
    M = readmatrix(filename);
end
if nargout == 0
    disp(M);
    return;
end
A = M;
end

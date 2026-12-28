function c = splitlines(str)
% SPLITLINES  Split a char array at newline characters into a cell array.
str = strrep(str, sprintf('\r\n'), sprintf('\n'));
c = strsplit(str, sprintf('\n'));
end

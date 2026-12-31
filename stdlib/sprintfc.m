function c = sprintfc(fmt, A)
% SPRINTFC  Format each element of an array into a cell array of strings.
%   C = sprintfc(FMT, A) applies sprintf(FMT, element) to every element of
%   A and returns a cell array with the same size as A.
if nargin < 2
    error('Adytum:InvalidArgument', 'sprintfc: FMT and A are required');
end
if isstring(fmt)
    fmt = char(fmt);
end
if ~ischar(fmt)
    error('Adytum:InvalidArgument', 'sprintfc: FMT must be a character vector');
end
sz = size(A);
c = cell(sz);
if iscell(A)
    for i = 1:numel(A)
        c{i} = sprintf(fmt, A{i});
    end
else
    for i = 1:numel(A)
        c{i} = sprintf(fmt, A(i));
    end
end
end

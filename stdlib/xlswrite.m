function xlswrite(filename, A, sheet)
% XLSWRITE  Write a numeric matrix to a single-sheet .xlsx file.
%   xlswrite(filename, A) writes matrix A to the first worksheet using the
%   built-in xlsx writer (same engine as xlsxwrite). The optional sheet
%   argument is accepted and ignored: only one worksheet is written in 1.x.
    if nargin < 2
        error('Adytum:InvalidArgument', 'xlswrite: expected (filename, A)');
    end
    if ~ischar(filename)
        error('Adytum:InvalidArgument', 'xlswrite: filename must be char');
    end
    if isempty(A) || ~isnumeric(A)
        error('Adytum:InvalidArgument', 'xlswrite: A must be a non-empty numeric matrix');
    end
    xlsxwrite(filename, A);
end

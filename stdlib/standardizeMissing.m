function B = standardizeMissing(A, indicator)
% STANDARDIZEMISSING  Replace standard missing values with a chosen marker.
%   B = standardizeMissing(A, indicator): numeric arrays replace NaN by
%   indicator; cellstr/char replace '' or '<missing>' by indicator; tables
%   apply the same per column (numeric columns use a numeric indicator,
%   text columns use a char indicator).
    if nargin < 2
        error('Adytum:InvalidArgument', 'standardizeMissing: expected (A, indicator)');
    end
    if istable(A)
        names = fieldnames(A);
        outCols = {};
        outNames = {};
        for j = 1:numel(names)
            col = A.(names{j});
            outCols{numel(outCols) + 1} = standardize_col(col, indicator);
            outNames{numel(outNames) + 1} = names{j};
        end
        B = table(outCols{:}, 'VariableNames', outNames);
        return;
    end
    B = standardize_col(A, indicator);
end

function B = standardize_col(A, indicator)
    if istable(A)
        B = standardizeMissing(A, indicator);
        return;
    end
    if isnumeric(A) || islogical(A)
        B = double(A);
        if isnumeric(indicator) && numel(indicator) == 1
            for i = 1:numel(B)
                if B(i) ~= B(i)
                    B(i) = indicator;
                end
            end
        end
        return;
    end
    if iscell(A)
        B = A;
        for i = 1:numel(B)
            s = B{i};
            if ischar(s) && (isempty(s) || strcmp(s, '<missing>'))
                if ischar(indicator)
                    B{i} = indicator;
                end
            end
        end
        return;
    end
    if ischar(A)
        if isempty(A) || strcmp(A, '<missing>')
            if ischar(indicator)
                B = indicator;
            else
                B = A;
            end
        else
            B = A;
        end
        return;
    end
    error('Adytum:InvalidArgument', 'standardizeMissing: unsupported input type');
end

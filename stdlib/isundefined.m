function B = isundefined(A)
% ISUNDEFINED  Logical map of missing/undefined entries.
%   B = isundefined(A): numeric/logical arrays mark NaN entries; char/cellstr
%   mark empty strings or '<missing>'; categorical structs mark
%   '<undefined>'; tables return a table of logical columns.
    if istable(A)
        names = fieldnames(A);
        outCols = {};
        outNames = {};
        for j = 1:numel(names)
            col = A.(names{j});
            res = isundefined(col);
            outCols{numel(outCols) + 1} = res(:);
            outNames{numel(outNames) + 1} = names{j};
        end
        B = table(outCols{:}, 'VariableNames', outNames);
        return;
    end
    if isstruct(A) && isfield(A, 'Values') && isfield(A, 'Categories')
        vals = A.Values;
        n = numel(vals);
        B = zeros(n, 1);
        for i = 1:n
            s = vals{i};
            if ischar(s) && (strcmp(s, '<undefined>') || isempty(s))
                B(i) = 1;
            end
        end
        return;
    end
    if isnumeric(A) || islogical(A)
        B = zeros(size(A));
        for i = 1:numel(A)
            if A(i) ~= A(i)
                B(i) = 1;
            end
        end
        return;
    end
    if iscell(A)
        B = zeros(size(A));
        for i = 1:numel(A)
            s = A{i};
            if ischar(s) && (isempty(s) || strcmp(s, '<missing>'))
                B(i) = 1;
            end
        end
        return;
    end
    if ischar(A)
        B = 0;
        if isempty(A) || strcmp(A, '<missing>')
            B = 1;
        end
        return;
    end
    error('Adytum:InvalidArgument', 'isundefined: unsupported input type');
end

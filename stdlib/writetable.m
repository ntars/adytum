function writetable(T, filename, varargin)
% WRITETABLE  Write a table to a delimited text file (header + rows).
%   writetable(T, filename) writes comma-separated values with variable
%   names as the first row. Numeric values use %.15g; NaN -> 'NaN';
%   text fields are quoted when they contain the delimiter, a quote or a
%   newline (internal quotes are doubled). RowNames written when
%   'WriteRowNames' is true.
    if ~istable(T)
        error('Adytum:InvalidArgument', 'writetable: first argument must be a table');
    end
    delim = ',';
    write_row_names = false;
    i = 1;
    while i <= numel(varargin)
        if ischar(varargin{i}) && i < numel(varargin)
            if strcmpi(varargin{i}, 'Delimiter')
                delim = varargin{i + 1};
                i = i + 2;
                continue;
            elseif strcmpi(varargin{i}, 'WriteRowNames')
                write_row_names = varargin{i + 1};
                i = i + 2;
                continue;
            end
        end
        i = i + 1;
    end
    names = fieldnames(T);
    n = numel(names);
    m = size(T, 1);
    fid = fopen(filename, 'w');
    if fid < 0
        error('Adytum:FileNotFound', 'writetable: cannot open file for writing');
    end
    % header
    head = '';
    if write_row_names
        head = [head 'RowNames' delim];
    end
    for c = 1:n
        if c > 1
            head = [head delim];
        end
        head = [head quote_field(names{c}, delim)];
    end
    fprintf(fid, '%s\n', head);
    % rows
    for r = 1:m
        line = '';
        if write_row_names
            rn = '';
            if ~isempty(T.Properties.RowNames)
                rn = T.Properties.RowNames{r};
            end
            line = [line quote_field(rn, delim) delim];
        end
        for c = 1:n
            if c > 1
                line = [line delim];
            end
            col = T.(names{c});
            val = col(r);
            if iscell(col)
                v = val;
                if ischar(v)
                    line = [line quote_field(v, delim)];
                else
                    line = [line quote_field(num2str(v), delim)];
                end
            elseif isnumeric(col) || islogical(col)
                if isnan(val)
                    line = [line 'NaN'];
                else
                    line = [line sprintf('%.15g', val)];
                end
            elseif ischar(val)
                line = [line quote_field(val, delim)];
            else
                line = [line quote_field(num2str(val), delim)];
            end
        end
        fprintf(fid, '%s\n', line);
    end
    fclose(fid);
end

function s = quote_field(s, delim)
    if ~ischar(s)
        s = num2str(s);
    end
    need = false;
    for k = 1:numel(s)
        ch = s(k);
        if ch == delim(1) || ch == '"' || ch == sprintf('\n') || ch == sprintf('\r')
            need = true;
            break;
        end
    end
    if need
        s = ['"' strrep(s, '"', '""') '"'];
    end
end

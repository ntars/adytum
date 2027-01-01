function writetable(T, filename, varargin)
% WRITETABLE  Write a table to a delimited text or .xlsx file.
%   writetable(T, filename) writes variable names as the first row for text
%   output; .xlsx output writes a real OOXML workbook via xlsxwrite.
    if ~istable(T)
        error('Adytum:InvalidArgument', 'writetable: first argument must be a table');
    end
    delim = ',';
    write_row_names = false;
    write_var_names = true;
    i = 1;
    while i <= numel(varargin)
        if (ischar(varargin{i}) || isstring(varargin{i})) && i < numel(varargin)
            key = lower(char(varargin{i}));
            if strcmp(key, 'delimiter')
                delim = unescape_delim(varargin{i + 1});
                i = i + 2;
                continue;
            elseif strcmp(key, 'writerownames')
                write_row_names = varargin{i + 1};
                i = i + 2;
                continue;
            elseif strcmp(key, 'writevariablenames')
                write_var_names = varargin{i + 1};
                i = i + 2;
                continue;
            end
        end
        i = i + 1;
    end
    names = fieldnames(T);
    n = numel(names);
    m = size(T, 1);
    fname = char(filename);
    if numel(fname) >= 5 && strcmpi(fname(end-4:end), '.xlsx')
        rows = m + double(write_var_names);
        C = cell(rows, n);
        if write_var_names
            for c = 1:n
                C{1, c} = names{c};
            end
        end
        for c = 1:n
            col = T.(names{c});
            for r = 1:m
                if iscell(col)
                    val = col{r};
                elseif isstring(col)
                    val = char(col(r));
                else
                    val = col(r);
                end
                if isstring(val)
                    val = char(val);
                end
                C{r + double(write_var_names), c} = val;
            end
        end
        xlsxwrite(fname, C);
        return;
    end
    fid = fopen(filename, 'w');
    if fid < 0
        error('Adytum:FileNotFound', 'writetable: cannot open file for writing');
    end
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
    if write_var_names
        fprintf(fid, '%s\n', head);
    end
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
            if iscell(col)
                val = col{r};
            else
                val = col(r);
            end
            if ischar(val)
                line = [line quote_field(val, delim)];
            elseif isstring(val)
                line = [line quote_field(char(val), delim)];
            elseif isnumeric(val) || islogical(val)
                if isnan(val)
                    line = [line 'NaN'];
                else
                    line = [line sprintf('%.15g', val)];
                end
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

function d = unescape_delim(v)
d = char(v);
if numel(d) == 2 && d(1) == '\\'
    if d(2) == 't'
        d = sprintf('\t');
    elseif d(2) == 'n'
        d = sprintf('\n');
    elseif d(2) == 'r'
        d = sprintf('\r');
    elseif d(2) == '\\'
        d = '\\';
    end
end
end

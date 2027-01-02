function T = readtable(filename, varargin)
% READTABLE  Read a delimited text file into a table with CSV quoting.
%   T = readtable(filename) reads comma-delimited text. The first row is used
%   as variable names when it contains non-numeric entries; otherwise columns
%   are named Var1..VarN. Numeric columns become double; other columns become
%   cell arrays of char. Empty fields in numeric columns become NaN.
%   Name-Value: 'Delimiter', 'ReadVariableNames', 'TreatAsMissing', 'NumHeaderLines'.
%   'TextType', 'ReadRowNames', 'PreserveVariableNames'.
    delim = '';
    use_header = true;
    num_header = 0;
    treat_missing = {''};
    text_type = 'char';
    read_rownames = false;
    preserve_var_names = false;
    i = 1;
    while i <= numel(varargin)
        if (ischar(varargin{i}) || isstring(varargin{i})) && i < numel(varargin)
            key = lower(char(varargin{i}));
            if strcmp(key, 'delimiter')
                delim = unescape_delim(varargin{i + 1});
                i = i + 2;
                continue;
            elseif strcmp(key, 'readvariablenames')
                use_header = opt_flag(varargin{i + 1});
                i = i + 2;
                continue;
            elseif strcmp(key, 'readrownames')
                read_rownames = opt_flag(varargin{i + 1});
                i = i + 2;
                continue;
            elseif strcmp(key, 'preservevariablenames')
                preserve_var_names = opt_flag(varargin{i + 1});
                i = i + 2;
                continue;
            elseif strcmp(key, 'numheaderlines')
                num_header = varargin{i + 1};
                i = i + 2;
                continue;
            elseif strcmp(key, 'treatasmissing')
                treat_missing = varargin{i + 1};
                i = i + 2;
                continue;
            elseif strcmp(key, 'texttype')
                text_type = lower(char(varargin{i + 1}));
                i = i + 2;
                continue;
            end
        end
        i = i + 1;
    end
    fname = char(filename);
    if numel(fname) >= 5 && strcmpi(fname(end-4:end), '.xlsx')
        M = xlsxread(fname);
        if isempty(M)
            T = table();
            return;
        end
        if iscell(M)
            [nr, nc] = size(M);
            use_hdr = use_header && nr > 1;
            if use_hdr
                for c = 1:nc
                    if ~(ischar(M{1, c}) || isstring(M{1, c}))
                        use_hdr = false;
                        break;
                    end
                end
            end
            names = cell(1, nc);
            if use_hdr
                for c = 1:nc
                    names{c} = char(M{1, c});
                end
                data_start = 2;
            else
                for c = 1:nc
                    names{c} = sprintf('Var%d', c);
                end
                data_start = 1;
            end
            nrows = nr - data_start + 1;
            if nrows < 0
                nrows = 0;
            end
            cols = cell(1, nc);
            for c = 1:nc
                allnum = nrows > 0;
                for r = 1:nrows
                    v = M{data_start + r - 1, c};
                    if ~(isnumeric(v) || islogical(v))
                        allnum = false;
                        break;
                    end
                end
                if allnum
                    vcol = zeros(nrows, 1);
                    for r = 1:nrows
                        vcol(r) = double(M{data_start + r - 1, c});
                    end
                    cols{c} = vcol;
                else
                    ccol = cell(nrows, 1);
                    for r = 1:nrows
                        v = M{data_start + r - 1, c};
                        if ischar(v)
                            ccol{r} = v;
                        elseif isstring(v)
                            ccol{r} = char(v);
                        elseif isnumeric(v) || islogical(v)
                            if isnan(double(v))
                                ccol{r} = '';
                            else
                                ccol{r} = num2str(v);
                            end
                        else
                            ccol{r} = '';
                        end
                    end
                    if strcmp(text_type, 'string')
                        cols{c} = string(ccol);
                    else
                        cols{c} = ccol;
                    end
                end
            end
            if preserve_var_names
                T = table(cols{:}, 'VariableNames', names, 'VariableNamingRule', 'preserve');
            else
                T = table(cols{:}, 'VariableNames', names);
            end
            return;
        end
        if size(M, 1) > 1 && all(isnan(M(1, :)))
            M = M(2:end, :);
        end
        [nr, nc] = size(M);
        cols = cell(1, nc);
        names = cell(1, nc);
        for c = 1:nc
            cols{c} = M(:, c);
            names{c} = sprintf('Var%d', c);
        end
        if preserve_var_names
            T = table(cols{:}, 'VariableNames', names, 'VariableNamingRule', 'preserve');
        else
            T = table(cols{:}, 'VariableNames', names);
        end
        return;
    end
    if strcmp(delim, '')
        raw = fileread(filename);
        if contains(raw, sprintf('\t'))
            delim = sprintf('\t');
        elseif contains(raw, ';')
            delim = ';';
        else
            delim = ',';
        end
    end

    % Read all lines (handles CRLF and no trailing newline).
    fid = fopen(filename, 'r');
    if fid < 0
        error('Adytum:FileNotFound', 'readtable: cannot open file');
    end
    raw_lines = {};
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break;
        end
        raw_lines{end + 1} = line;
    end
    fclose(fid);

    % Strip UTF-8 BOM from first line.
    if ~isempty(raw_lines)
        first = raw_lines{1};
        if numel(first) >= 1 && double(first(1)) == 65279
            raw_lines{1} = first(2:end);
        elseif numel(first) >= 3 && double(first(1)) == 239 && double(first(2)) == 187 && double(first(3)) == 191
            raw_lines{1} = first(4:end);
        end
    end

    % Skip header lines.
    if num_header > 0
        if num_header >= numel(raw_lines)
            raw_lines = {};
        else
            raw_lines = raw_lines(num_header + 1:end);
        end
    end

    % Parse CSV state machine: quoted fields, "" escape, comma/newline inside quotes.
    rows = {};
    cur_row = {};
    field = '';
    in_quotes = false;
    i = 1;
    nchars = 0;
    % concatenate all lines into one buffer with \n
    buf = '';
    for k = 1:numel(raw_lines)
        buf = [buf raw_lines{k} sprintf('\n')];
    end
    n = numel(buf);
    field_start = true;
    row_has_field = false;
    i = 1;
    while i <= n
        ch = buf(i);
        if in_quotes
            if ch == '"'
                if i + 1 <= n && buf(i + 1) == '"'
                    field = [field '"'];
                    i = i + 2;
                    continue;
                else
                    in_quotes = false;
                    i = i + 1;
                    continue;
                end
            else
                field = [field ch];
                i = i + 1;
                continue;
            end
        end
        if ch == '"'
            in_quotes = true;
            row_has_field = true;
            i = i + 1;
            continue;
        end
        if ch == delim(1)
            cur_row{end + 1} = field;
            field = '';
            row_has_field = true;
            i = i + 1;
            continue;
        end
        if ch == sprintf('\n')
            if row_has_field || ~isempty(field)
                cur_row{end + 1} = field;
            end
            if ~isempty(cur_row)
                rows{end + 1} = cur_row;
            end
            cur_row = {};
            field = '';
            row_has_field = false;
            i = i + 1;
            continue;
        end
        if ch == sprintf('\r')
            i = i + 1;
            continue;
        end
        field = [field ch];
        row_has_field = true;
        i = i + 1;
    end
    if row_has_field || ~isempty(field)
        cur_row{end + 1} = field;
    end
    if ~isempty(cur_row)
        rows{end + 1} = cur_row;
    end

    % Remove empty trailing rows.
    while ~isempty(rows) && isempty(rows{end})
        rows(end) = [];
    end

    if isempty(rows)
        T = table();
        return;
    end

    % Determine number of columns from the widest row; pad ragged rows
    % with empty fields (missing values become NaN / '' after inference).
    ncols = 0;
    for r = 1:numel(rows)
        if numel(rows{r}) > ncols
            ncols = numel(rows{r});
        end
    end
    for r = 1:numel(rows)
        while numel(rows{r}) < ncols
            rows{r}{end + 1} = '';
        end
    end

    % ReadRowNames: first column supplies row names, not a table variable.
    row_names_all = {};
    if read_rownames && ncols > 1
        row_names_all = cell(numel(rows), 1);
        for r = 1:numel(rows)
            row_names_all{r} = rows{r}{1};
            rows{r} = rows{r}(2:end);
        end
        ncols = ncols - 1;
    end

    % Header detection.
    header = {};
    data_start = 1;
    if use_header
        first_row = rows{1};
        is_text_header = false;
        for c = 1:ncols
            v = str2double(first_row{c});
            if isnan(v) && ~isempty(strtrim(first_row{c}))
                is_text_header = true;
                break;
            end
        end
        if is_text_header
            header = first_row;
            data_start = 2;
        end
    end
    if isempty(header)
        for c = 1:ncols
            header{c} = ['Var' num2str(c)];
        end
    end

    % Row names: keep data rows only (skip the header row when present),
    % ensure unique non-empty strings as required by table.
    row_names = {};
    if read_rownames && ~isempty(row_names_all)
        row_names = row_names_all(data_start:end);
        seen_rn = {};
        for r = 1:numel(row_names)
            nm = row_names{r};
            if isempty(nm)
                nm = ['Row' num2str(r)];
            end
            base = nm;
            k = 2;
            while ismember(nm, seen_rn)
                nm = [base '_' num2str(k)];
                k = k + 1;
            end
            seen_rn{end + 1} = nm;
            row_names{r} = nm;
        end
    end

    % Clean variable names (replace non-identifier chars with _, ensure uniqueness).
    if ~preserve_var_names
        for c = 1:ncols
            nm = header{c};
            nm = strtrim(nm);
            if isempty(nm)
                nm = ['Var' num2str(c)];
            end
            cleaned = '';
            for k = 1:numel(nm)
                ch = nm(k);
                if (ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z') || (ch >= '0' && ch <= '9') || ch == '_'
                    cleaned = [cleaned ch];
                else
                    cleaned = [cleaned '_'];
                end
            end
            if ~isempty(cleaned) && cleaned(1) >= '0' && cleaned(1) <= '9'
                cleaned = ['_' cleaned];
            end
            if isempty(cleaned)
                cleaned = ['Var' num2str(c)];
            end
            header{c} = cleaned;
        end
    end
    % uniqueness
    seen = {};
    for c = 1:ncols
        base = header{c};
        if isempty(base)
            base = ['Var' num2str(c)];
        end
        nm = base;
        k = 2;
        while ismember(nm, seen)
            nm = [base '_' num2str(k)];
            k = k + 1;
        end
        seen{end + 1} = nm;
        header{c} = nm;
    end

    nrows = numel(rows) - data_start + 1;
    if nrows < 0
        nrows = 0;
    end

    % Type inference per column.
    cols = cell(1, ncols);
    for c = 1:ncols
        col_data = cell(nrows, 1);
        for r = 1:nrows
            col_data{r} = rows{data_start + r - 1}{c};
        end
        % check missing
        is_missing = false(nrows, 1);
        for r = 1:nrows
            v = col_data{r};
            for mm = 1:numel(treat_missing)
                if strcmp(v, treat_missing{mm})
                    is_missing(r) = true;
                end
            end
            if strcmp(v, '<missing>') || strcmp(v, 'NaN') || strcmp(v, 'NA')
                is_missing(r) = true;
            end
        end
        % try numeric
        nums = zeros(nrows, 1);
        allnum = true;
        for r = 1:nrows
            if is_missing(r)
                nums(r) = NaN;
            else
                v = str2double(col_data{r});
                if isnan(v) && ~strcmp(col_data{r}, 'NaN') && ~strcmp(col_data{r}, 'NA')
                    allnum = false;
                    break;
                end
                nums(r) = v;
            end
        end
        if allnum
            cols{c} = nums;
        else
            % logical check
            alllog = true;
            for r = 1:nrows
                if ~is_missing(r)
                    v = lower(strtrim(col_data{r}));
                    if ~strcmp(v, 'true') && ~strcmp(v, 'false') && ~strcmp(v, '1') && ~strcmp(v, '0')
                        alllog = false;
                        break;
                    end
                end
            end
            if alllog && nrows > 0
                lg = false(nrows, 1);
                for r = 1:nrows
                    if is_missing(r)
                        lg(r) = false;
                    else
                        v = lower(strtrim(col_data{r}));
                        lg(r) = strcmp(v, 'true') || strcmp(v, '1');
                    end
                end
                cols{c} = lg;
            else
                if strcmp(text_type, 'string')
                    cols{c} = string(col_data);
                else
                    cols{c} = col_data;
                end
            end
        end
    end

    if preserve_var_names
        T = table(cols{:}, 'VariableNames', header, 'RowNames', row_names, ...
                  'VariableNamingRule', 'preserve');
    else
        T = table(cols{:}, 'VariableNames', header, 'RowNames', row_names);
    end
end

function b = opt_flag(v)
if ischar(v) || isstring(v)
    s = lower(strtrim(char(v)));
    b = strcmp(s, 'true') || strcmp(s, '1') || strcmp(s, 'yes') || strcmp(s, 'on');
else
    b = logical(v);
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

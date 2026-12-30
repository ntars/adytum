function C = textscan(src, fmt, varargin)
% TEXTSCAN  Read formatted data into a cell array of columns.
%   C = textscan(str, fmt, ...) parses the char input; C = textscan(fid, fmt, ...)
%   reads the remaining lines of an open file handle. Supported conversion
%   specifiers: %f, %d, %s (one column each); unsupported specifiers raise
%   Adytum:InvalidArgument. Name-Value: 'Delimiter' (char), 'HeaderLines'
%   (number of leading lines to skip), 'MultipleDelimsAsOne' (logical).
    if nargin < 2
        error('Adytum:InvalidArgument', 'textscan: expected (src, fmt)');
    end
    if ~ischar(fmt)
        error('Adytum:InvalidArgument', 'textscan: fmt must be a char array');
    end
    % Parse format specifiers.
    ncols = 0;
    types = {};
    i = 1;
    nfmt = numel(fmt);
    has_comma = 0;
    while i <= nfmt
        ch = fmt(i);
        if ch == ','
            has_comma = 1;
        end
        if ch == '%'
            if i + 1 <= nfmt && fmt(i + 1) == '%'
                i = i + 2;
                continue;
            end
            j = i + 1;
            while j <= nfmt && ~isletter(fmt(j))
                if fmt(j) == ',' || fmt(j) == ' '
                    has_comma = 0;
                end
                j = j + 1;
            end
            if j > nfmt
                error('Adytum:InvalidArgument', 'textscan: incomplete format specifier');
            end
            spec = fmt(j);
            if spec == 'f' || spec == 'd' || spec == 'n' || spec == 'g'
                types{numel(types) + 1} = 'f';
            elseif spec == 's' || spec == 'q' || spec == 'c'
                types{numel(types) + 1} = 's';
            else
                error('Adytum:InvalidArgument', 'textscan: unsupported format specifier');
            end
            ncols = ncols + 1;
            i = j + 1;
            continue;
        end
        i = i + 1;
    end
    if ncols == 0
        error('Adytum:InvalidArgument', 'textscan: no conversion specifier in format');
    end
    delim = '';
    header_lines = 0;
    multi_one = 1;
    k = 1;
    while k <= numel(varargin)
        if k + 1 <= numel(varargin) && ischar(varargin{k})
            key = varargin{k};
            if strcmpi(key, 'Delimiter')
                delim = varargin{k + 1};
                k = k + 2;
                continue;
            elseif strcmpi(key, 'HeaderLines')
                header_lines = varargin{k + 1};
                k = k + 2;
                continue;
            elseif strcmpi(key, 'MultipleDelimsAsOne')
                multi_one = varargin{k + 1};
                k = k + 2;
                continue;
            end
        end
        k = k + 1;
    end
    % Obtain lines either from a char string or from a file handle.
    if ischar(src)
        text = src;
        lines = splitlines(text);
    elseif isnumeric(src)
        lines = {};
        while true
            ln = fgetl(src);
            if ~ischar(ln)
                break;
            end
            lines{numel(lines) + 1} = ln;
        end
    else
        error('Adytum:InvalidArgument', 'textscan: src must be char or a file id');
    end
    if header_lines > 0
        if header_lines >= numel(lines)
            lines = {};
        else
            lines = lines(header_lines + 1:end);
        end
    end
    if strcmp(delim, '')
        if has_comma
            delim = ',';
        else
            delim = ' ';
        end
    end
    % Accumulate column values.
    cols = cell(1, ncols);
    for j = 1:ncols
        if strcmp(types{j}, 'f')
            cols{j} = zeros(0, 1);
        else
            cols{j} = cell(0, 1);
        end
    end
    for li = 1:numel(lines)
        line = lines{li};
        if ~ischar(line)
            continue;
        end
        line = strtrim(line);
        if isempty(line)
            continue;
        end
        line = strrep(line, sprintf('\t'), ' ');
        if delim == ' '
            parts = strsplit(line, ' ');
            toks = {};
            for q = 1:numel(parts)
                if ~isempty(parts{q})
                    toks{numel(toks) + 1} = parts{q};
                end
            end
        else
            toks = strsplit(line, delim);
            if multi_one && numel(toks) > 0
                % consecutive delimiters are already collapsed by strsplit
            end
        end
        for j = 1:ncols
            if j <= numel(toks)
                tok = toks{j};
                if strcmp(types{j}, 'f')
                    v = str2double(tok);
                    cols{j} = [cols{j}; v];
                else
                    cols{j}{numel(cols{j}) + 1} = tok;
                end
            else
                if strcmp(types{j}, 'f')
                    cols{j} = [cols{j}; NaN];
                else
                    cols{j}{numel(cols{j}) + 1} = '';
                end
            end
        end
    end
    C = cols;
end

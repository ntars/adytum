function writecell(C, filename)
% WRITECELL  Write a cell array to a CSV text file or .xlsx workbook.
if ischar(filename) && numel(filename) >= 5 && strcmpi(filename(end-4:end), '.xlsx')
    xlsxwrite(filename, C);
    return;
end
fid = fopen(filename, 'w');
if fid < 0
    error('Adytum:FileNotFound', 'writecell: cannot open file for writing');
end
[nr, nc] = size(C);
for r = 1:nr
    line = '';
    for c = 1:nc
        if c > 1
            line = [line ','];
        end
        v = C{r, c};
        if ischar(v)
            need = ~isempty(strfind(v, ',')) || ~isempty(strfind(v, '"')) || ~isempty(strfind(v, sprintf('\n')));
            if need
                v2 = strrep(v, '"', '""');
                line = [line '"' v2 '"'];
            else
                line = [line v];
            end
        elseif isnumeric(v)
            if isempty(v)
                line = line;
            elseif isnan(v)
                line = [line 'NaN'];
            else
                line = [line sprintf('%.15g', v)];
            end
        elseif isstring(v)
            line = [line char(v)];
        end
    end
    fprintf(fid, '%s\n', line);
end
fclose(fid);
end

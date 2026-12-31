function S = readlines(filename, varargin)
% READLINES  Read text file lines as a string array (column).
% Options: 'EmptyLineRule' ('keep'|'skip'|'read'; default keep).
if ~ischar(filename) && ~isstring(filename)
    error('Adytum:InvalidArgument', 'readlines: expected a file name');
end
if isstring(filename), filename = char(filename); end
empty_rule = 'keep';
for k = 1:2:numel(varargin)
    if k + 1 <= numel(varargin) && ischar(varargin{k}) && strcmpi(varargin{k}, 'EmptyLineRule')
        empty_rule = lower(varargin{k + 1});
    end
end
fid = fopen(filename, 'r');
if fid < 0
    error('Adytum:FileNotFound', 'readlines: cannot open file');
end
lines = {};
while true
    t = fgetl(fid);
    if ~ischar(t)
        break;
    end
    lines{end + 1} = t;
end
fclose(fid);
if strcmp(empty_rule, 'skip')
    keep = {};
    for k = 1:numel(lines)
        if ~isempty(lines{k})
            keep{end + 1} = lines{k};
        end
    end
    lines = keep;
end
S = [];
for k = 1:numel(lines)
    s = string(lines{k});
    if isempty(S)
        S = s;
    else
        S = [S; s];
    end
end
if isempty(S)
    S = string('');
    S = S(1); % keep string type; empty line list -> 1x0? return empty string array
end
end

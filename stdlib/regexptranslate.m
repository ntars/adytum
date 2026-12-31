function s = regexptranslate(op, str)
% REGEXPTRANSLATE  Translate strings for use as regular expressions.
% op = 'escape' escapes regex metacharacters; op = 'wildcard' converts
% '*' to '.*' and '?' to '.' while escaping other metacharacters.
if nargin < 2
    error('Adytum:InvalidArgument', 'regexptranslate: two inputs are required');
end
if ~ischar(op) || ~ischar(str)
    error('Adytum:InvalidArgument', 'regexptranslate: inputs must be character vectors');
end
s = '';
if strcmp(op, 'escape')
    for i = 1:numel(str)
        c = str(i);
        if any(c == '.^$*+?\[]{}()|\')
            s = [s '\' c];
        else
            s = [s c];
        end
    end
elseif strcmp(op, 'wildcard')
    for i = 1:numel(str)
        c = str(i);
        if c == '*'
            s = [s '.*'];
        elseif c == '?'
            s = [s '.'];
        elseif any(c == '.^$+[]{}()|\')
            s = [s '\' c];
        else
            s = [s c];
        end
    end
else
    error('Adytum:InvalidArgument', 'regexptranslate: unknown op');
end
end

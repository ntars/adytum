function c = categorical(x)
% CATEGORICAL  Categorical array (struct): Categories (unique) + Values.
if iscell(x)
    vals = x(:);
elseif ischar(x)
    vals{1} = x;
else
    error('Adytum:InvalidArgument', 'categorical: expected a cell array of strings');
end
cats = {};
for k = 1:numel(vals)
    v = vals{k};
    found = 0;
    for j = 1:numel(cats)
        if strcmp(v, cats{j})
            found = 1;
            break;
        end
    end
    if ~found
        cats{end + 1} = v;
    end
end
c.Categories = cats;
c.Values = vals;
end

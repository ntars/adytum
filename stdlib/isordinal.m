function tf = isordinal(o)
% ISORDINAL  True when o is an ordinal categorical array.
if isstruct(o) && isfield(o, 'Ordinal')
    tf = logical(o.Ordinal);
else
    tf = strcmp(class(o), 'ordinal');
end
end

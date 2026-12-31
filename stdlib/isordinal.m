function tf = isordinal(o)
% ISORDINAL  True when o is an ordinal array.
tf = strcmp(class(o), 'ordinal');
end

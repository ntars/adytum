function tf = isdatetime(x)
% ISDATETIME  True when x is a datetime value.
tf = strcmp(class(x), 'datetime');
end

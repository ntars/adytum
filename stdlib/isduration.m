function tf = isduration(x)
% ISDURATION  True when x is a duration value.
tf = strcmp(class(x), 'duration');
end

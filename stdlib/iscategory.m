function tf = iscategory(c)
% ISCATEGORY  True when c is a categorical array descriptor.
tf = isstruct(c) && isfield(c, 'Categories') && isfield(c, 'Values');
end

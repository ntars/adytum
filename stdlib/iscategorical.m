function tf = iscategorical(x)
% ISCATEGORICAL  True when x is a categorical array (struct with
% Categories and Values fields).
tf = isstruct(x) && isfield(x, 'Categories') && isfield(x, 'Values');
end

function s = summary(A)
% SUMMARY  Compact summary struct for a table or array.
if istable(A)
    s = struct('Variables', {fieldnames(A)}, 'NumRows', height(A), 'NumVariables', width(A));
else
    sz = size(A);
    s = struct('Size', sz, 'Class', class(A), 'Numel', numel(A));
end
end

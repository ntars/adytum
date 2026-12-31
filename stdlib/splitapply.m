function out = splitapply(func, X, G)
% SPLITAPPLY  Apply a function to groups of data.
G = G(:);
X = X(:);
ID = unique(G);
out = zeros(numel(ID), 1);
for k = 1:numel(ID)
    vals = X(G == ID(k));
    out(k) = func(vals);
end
end

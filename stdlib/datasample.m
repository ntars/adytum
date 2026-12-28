function y = datasample(data, k)
% DATASAMPLE  Random sample without replacement from the columns of data.
if nargin < 2
    k = 1;
end
m = numel(data);
idx = randperm(m);
y = data(idx(1:k));
end

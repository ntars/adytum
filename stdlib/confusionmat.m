function [C, order] = confusionmat(known, predicted)
% CONFUSIONMAT  Confusion matrix between known and predicted labels.
k = known(:);
p = predicted(:);
allv = unique([k; p]);
order = allv;
m = numel(allv);
C = zeros(m, m);
for i = 1:numel(k)
    a = find(allv == k(i));
    b = find(allv == p(i));
    C(a, b) = C(a, b) + 1;
end
end

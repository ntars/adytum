function [c, ia, ib] = setxor(a, b)
% SETXOR  Values appearing in a or b but not both (sorted).
a = a(:);
b = b(:);
c = [];
ia = [];
ib = [];
for i = 1:numel(a)
    if ~any(a(i) == b) && ~any(a(i) == c)
        c(end + 1) = a(i);
        ia(end + 1) = i;
    end
end
for j = 1:numel(b)
    if ~any(b(j) == a) && ~any(b(j) == c)
        c(end + 1) = b(j);
        ib(end + 1) = j;
    end
end
c = sort(c);
end

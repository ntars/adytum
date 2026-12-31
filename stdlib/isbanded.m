function tf = isbanded(A, lower, upper)
% ISBANDED  True when A is square and all nonzeros lie in the band.
[ m, n ] = size(A);
if m ~= n
    tf = false;
    return;
end
tf = true;
for i = 1:m
    for j = 1:n
        if (i - j > lower || j - i > upper) && A(i, j) ~= 0
            tf = false;
            return;
        end
    end
end
end

function RGB = ind2rgb(X, map)
% IND2RGB  Convert indexed image + colormap to RGB (MxNx3).
[m, n] = size(X);
RGB = zeros(m, n, 3);
for i = 1:m
    for j = 1:n
        k = round(X(i, j));
        if k < 1 || k > size(map, 1)
            k = 1;
        end
        RGB(i, j, 1) = map(k, 1);
        RGB(i, j, 2) = map(k, 2);
        RGB(i, j, 3) = map(k, 3);
    end
end
end

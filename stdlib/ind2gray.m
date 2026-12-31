function G = ind2gray(X, map)
% IND2GRAY  Convert indexed image with colormap to grayscale.
[m, n] = size(X);
G = zeros(m, n);
for i = 1:m
    for j = 1:n
        k = round(X(i, j)) + 1;
        if k < 1, k = 1; end
        if k > size(map, 1), k = size(map, 1); end
        G(i, j) = 0.299 * map(k, 1) + 0.587 * map(k, 2) + 0.114 * map(k, 3);
    end
end
end

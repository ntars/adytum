X = reshape(1:24, 2, 3, 4);
Y = ifftn(fftn(X));
result = double(max(abs(Y(:) - X(:))) < 1e-12);

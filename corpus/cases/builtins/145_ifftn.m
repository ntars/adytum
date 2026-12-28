X = ones(2, 2, 2);
Y = ifftn(fftn(X));
result = [real(Y(1, 1, 1)), real(Y(2, 2, 2)), imag(Y(1, 1, 1)), real(ifftn(1:4))'];

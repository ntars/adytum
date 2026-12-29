function A = idct2(C)
% IDCT2  Inverse 2-D discrete cosine transform.
A = dctbasis(size(C, 1))' * C * dctbasis(size(C, 2));
end

function C = dct2(A)
% DCT2  2-D discrete cosine transform (orthonormal type-II).
C = dctbasis(size(A, 1)) * A * dctbasis(size(A, 2))';
end

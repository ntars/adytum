% Tour of recent additions: N-D indexing, complex assignment, categorical,
% 3-D FFT roundtrip and Hadamard.
Z = zeros(2, 2, 2);
Z(:, :, 2) = 2 * eye(2);
A = complex(zeros(2, 2));
A(1, 2) = 1 + 2i;
c = categorical({'a', 'b', 'a'});
c2 = addcats(c, {'c'});
W = ifftn(fftn(ones(2, 2, 2)));
H = hadamard(4);

result = [Z(1, 1, 2), real(A(1, 2)), imag(A(1, 2)), ...
    numel(c2.Categories), sum(c == 'a'), real(W(2, 2, 2)), ...
    max(max(abs(H * H' - 4 * eye(4))))];

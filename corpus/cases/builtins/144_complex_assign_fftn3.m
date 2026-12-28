A = complex(zeros(2, 2));
A(1, 2) = 1 + 2i;
X = complex(zeros(2, 2, 2));
X(1, 1, 1) = 1 + 2i;
W = fftn(ones(2, 2, 2));
result = [real(A(1, 2)), imag(A(1, 2)), real(X(1, 1, 1)), imag(X(1, 1, 1)), ...
    real(W(1, 1, 1)), imag(W(2, 2, 2))];

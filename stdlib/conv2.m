function C = conv2(A, B)
% CONV2  2-D convolution (full) of matrices A and B.
[ma, na] = size(A);
[mb, nb] = size(B);
C = zeros(ma + mb - 1, na + nb - 1);
for i = 1:ma
    for j = 1:na
        for k = 1:mb
            for l = 1:nb
                C(i + k - 1, j + l - 1) = C(i + k - 1, j + l - 1) + A(i, j) * B(k, l);
            end
        end
    end
end
end

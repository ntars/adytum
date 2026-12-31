function r = corr2(A, B)
% CORR2  2-D correlation coefficient between matrices.
a = A(:) - mean(A(:));
b = B(:) - mean(B(:));
r = sum(a .* b) / sqrt(sum(a.^2) * sum(b.^2));
end

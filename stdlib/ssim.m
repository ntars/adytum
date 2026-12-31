function s = ssim(A, B)
% SSIM  Structural similarity index (global approximation).
A = double(A);
B = double(B);
muA = mean2(A); muB = mean2(B);
vA = mean((A(:) - muA).^2);
vB = mean((B(:) - muB).^2);
cov = mean((A(:) - muA) .* (B(:) - muB));
C1 = 0.01^2;
C2 = 0.03^2;
s = ((2 * muA * muB + C1) * (2 * cov + C2)) / ((muA^2 + muB^2 + C1) * (vA + vB + C2));
end

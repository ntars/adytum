A = reshape(mod((1:900)*37 + (1:900).^2, 101), 30, 30)/100;
S = sqrtm(A);
result = norm(S*S - A, 'fro')/norm(A, 'fro') < 1e-8;

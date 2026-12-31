ok1 = abs(mvnpdf([0 0], [0 0], eye(2)) - 1/(2*pi)) < 1e-12;
ok2 = abs(mvnpdf([1 0], [0 0], eye(2)) - exp(-0.5)/(2*pi)) < 1e-12;
X = mvnrnd([0 0], eye(2), 5);
ok3 = size(X, 1) == 5 && size(X, 2) == 2;
ok4 = all(isfinite(X(:)));
result = double([ok1 ok2 ok3 ok4]);

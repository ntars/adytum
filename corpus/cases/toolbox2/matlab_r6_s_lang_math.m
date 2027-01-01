% R6 S wave: language/containers/math (S01,S02,S03,S05,S10,S14-S18,S21,S22,S26,S28,S37,S38).
c = categorical({'a', 'b'; 'b', 'a'});
ok1 = isequal(size(c), [2 2]);
ok2 = false;
try
    cat(1, [1 2], [1 2 3]);
catch e
    ok2 = strcmp(e.identifier, 'Adytum:DimensionsMismatch');
end
ok3 = false;
try
    cat(2, [1; 2], [1; 2; 3]);
catch e
    ok3 = strcmp(e.identifier, 'Adytum:DimensionsMismatch');
end
[a1, b1] = cellfun(@(x) deal(x, x * 2), {1, 2});
[a2, b2] = arrayfun(@(x) deal(x, x * 2), 1:3);
ss = arrayfun(@(x) struct('v', x), 1:2);
ok4 = numel(a1) == 2 && numel(b1) == 2 && numel(a2) == 3 && numel(b2) == 3 && isstruct(ss) && numel(ss) == 2;
f = figure('Visible', 'off');
plot(1:3);
clf;
nc0 = numel(get(gca, 'Children'));
close(f);
ok5 = nc0 == 0;
ok6 = numel(sum(zeros(0, 3))) == 3 && numel(mean(zeros(0, 3))) == 3 && numel(prod(zeros(0, 3))) == 3 && numel(any(zeros(0, 3))) == 3;
ok7 = isinf(gamma(-1)) || isnan(gamma(-1));
ok8 = abs(gammaincinv(0.5, 2) - 1.678347) < 1e-5;
ok9 = isinf(gammaln(Inf));
f = figure('Visible', 'off');
plot(1:3);
hold on;
plot(4:6);
nc = numel(get(gca, 'Children'));
hold off;
close(f);
ok10 = nc == 2;
ok11 = strcmp(class(imrotate(uint8([1 2; 3 4]), 90)), 'uint8');
ok12 = abs(kurtosis([1 2 3 4]) + 1.36) < 1e-9;
p = legendre(2, 0.5);
ok13 = isequal(size(p), [1 3]) && abs(p(1) + 0.125) < 1e-12;
q = quantile([1 NaN 3 5], 0.5);
ok14 = abs(q - 3) < 1e-12;
A = [0 1; -1 0];
[U, T] = schur(A, 'complex');
ok15 = ~isreal(T) && ~isreal(U) && norm(U * T * U' - A) < 1e-9;
ok16 = abs(trimmean([1 2 3 4 100], 20) - 3) < 1e-9;
Tv = table([1; 2; 3], 'VariableNames', {'A'});
Bv = varfun(@mean, Tv);
Cv = varfun(@mean, Tv, 'OutputVariableNames', {'M'});
ok17 = strcmp(strjoin(Bv.Properties.VariableNames, ','), 'mean_A') && strcmp(strjoin(Cv.Properties.VariableNames, ','), 'M');
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17]);

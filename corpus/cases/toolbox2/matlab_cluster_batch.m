X = [0 0; 0.1 0.05; 10 10; 10.1 10.05];
[idx, C] = kmedoids(X, 2);
ok1 = idx(1) == idx(2) && idx(3) == idx(4) && idx(1) ~= idx(3);
ok2 = size(C, 1) == 2 && C(1, 1) < 1 && C(2, 1) > 9;
s = silhouette(X, idx);
ok3 = s(1) > 0.9 && mean(s) > 0.9;
ok4 = numel(s) == 4 && min(s) > 0.9;
result = double([ok1 ok2 ok3 ok4]);

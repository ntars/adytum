% Self-authored case: multi-output find/unique/ismember/min/max and num2str precision.
[u, ia, ic] = unique([3 1 2 1]);
[tf, loc] = ismember([2 5], [1 2 3]);
[r, c, v] = find([0 1; 2 0]);
[m, mi] = max([3 1 2]);
[mn, ni] = min([3 1 2]);
[M, MI] = max([1 5 3; 2 4 6], [], 2);
t1 = num2str(pi, 4);
t2 = num2str(3.14159, 2);
result = [numel(u), ia(1), ia(2), ic(1), tf(1), tf(2), loc(1), loc(2), ...
          r(1), c(1), v(1), m, mi, mn, ni, M(2), MI(2), ...
          strcmp(t1, '3.142'), strcmp(t2, '3.1')];

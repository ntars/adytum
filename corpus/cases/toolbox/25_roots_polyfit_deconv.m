% Self-authored case: polynomial roots, least-squares fit, polynomial division.
r = roots([1 -3 2]);
[rr, order] = sort(real(r));
p = polyfit([1 2 3 4], [2 5 10 17], 2);
[q, rem] = deconv([1 3 2], [1 1]);
r2 = roots([1 0 -1]);
result = [abs(p(1) - 1) < 1e-9, abs(p(2)) < 1e-9, abs(p(3) - 1) < 1e-9, ...
          numel(q) == 2 && q(1) == 1 && q(2) == 2, rem == 0, ...
          numel(r) == 2, abs(order(1) - 1) < 1e-9 || abs(order(2) - 1) < 1e-9, ...
          max(abs(real(r2) - [1 -1])) < 1e-9];

r = fzero(@(x) x^2 - 2, 1);
s = fzero(@(x) cos(x), [1 2]);
t = fzero(@(x) x^2 - 2, [-2 -1]);
u = fzero(@(x) x^3 - 2*x - 5, 2);
result = [round(r * 1e8), round(s * 1e8), round(t * 1e8), round(u * 1e8)];

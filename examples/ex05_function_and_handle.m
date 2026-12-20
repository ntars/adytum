% Anonymous handle composition (script-local functions covered by Rust tests).
f = @(x) x.^2 + 1;
g = @(h, x) h(x) + h(x + 1);
result = [f(2), f(3), g(f, 2)];

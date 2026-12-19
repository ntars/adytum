% Named and anonymous function handles.
f = @sin;
g = @pkg.fn;
h = @(x) x.^2 + 1;
k = @(x, y) x * y;
m = @() 1;
n = feval(f, 0);

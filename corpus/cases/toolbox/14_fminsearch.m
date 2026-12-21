f = @(v) (v(1)-3).^2 + (v(2)+1).^2;
x = fminsearch(f, [0 0]);
result = round(x * 100) / 100;

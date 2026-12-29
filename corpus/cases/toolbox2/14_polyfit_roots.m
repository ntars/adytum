p = polyfit([1 2 3], [1 4 9], 2);
r = roots([1 -3 2]);
result = [round(p(1) * 1e6) / 1e6, round(p(2) * 1e6) / 1e6, sort(real(r))'];

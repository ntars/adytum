function [x, fval] = intlinprog(f, intcon, A, b)
% INTLINPROG  Small mixed-integer LP: enumerate the integer variables in
% 0..9 (all variables must be listed in intcon) and keep the best feasible.
f = f(:)';
n = numel(f);
m = numel(intcon);
if m ~= n
  error('Adytum:InvalidArgument', 'intlinprog: this implementation handles all-integer problems');
end
best = [];
bf = inf;
% enumerate 0..9 for each variable via mixed-radix counter
total = 10^m;
for code = 0:(total - 1)
  v = zeros(1, m);
  c = code;
  for j = 1:m
    v(j) = mod(c, 10);
    c = floor(c / 10);
  end
  xv = v(:);
  if ~isempty(A) && any(A * xv > b(:) + 1e-12)
    continue;
  end
  val = f * xv;
  if val < bf - 1e-12
    bf = val;
    best = xv;
  end
end
if isempty(best)
  error('Adytum:InvalidArgument', 'intlinprog: no feasible integer point in 0..9');
end
x = best;
fval = bf;
end

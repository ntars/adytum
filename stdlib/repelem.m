function y = repelem(v, n)
% REPELEM  Repeat each element of a vector n times.
was_row = size(v, 1) == 1 && size(v, 2) > 1;
v = v(:);
y = zeros(numel(v) * n, 1);
for i = 1:numel(v)
    y((i - 1) * n + 1:i * n) = v(i);
end
if was_row
    y = y.';
end
end

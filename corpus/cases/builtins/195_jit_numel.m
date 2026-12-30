for k = 1:5
  n = arr_numel([1 2 3; 4 5 6]);
end
result = n;
disp(result);
function n = arr_numel(a)
  n = numel(a) + 0 * a(1);
end

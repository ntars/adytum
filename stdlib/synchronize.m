function J = synchronize(A, B)
% SYNCHRONIZE  Join two timetables on their common times (sorted).
ta = A.Time(:);
tb = B.Time(:);
common = [];
for i = 1:numel(ta)
  if any(tb == ta(i))
    common(end + 1) = ta(i);
  end
end
common = sort(common);
da = zeros(numel(common), size(A.Data, 2));
db = zeros(numel(common), size(B.Data, 2));
for i = 1:numel(common)
  ka = find(ta == common(i), 1);
  kb = find(tb == common(i), 1);
  da(i, :) = A.Data(ka, :);
  db(i, :) = B.Data(kb, :);
end
J = struct('Time', common, 'DataA', da, 'DataB', db);
end

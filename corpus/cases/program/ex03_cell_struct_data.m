% Cell and struct data processing.
recs = struct('name', {'a', 'b', 'c'}, 'score', {3, 7, 5});
total = 0;
names = cell(1, 3);
for k = 1:3
  total = total + recs(k).score;
  names{k} = recs(k).name;
end
result = [total, numel(names)];

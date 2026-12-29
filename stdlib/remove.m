function d = remove(d, key)
% REMOVE  Delete the entry with the given key from a dictionary.
keep = true(1, numel(d.ks));
for k = 1:numel(d.ks)
  if dicteq(d.ks{k}, key)
    keep(k) = false;
  end
end
d.ks = d.ks(keep);
d.vals = d.vals(keep);
end

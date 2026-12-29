function v = lookup(d, key)
% LOOKUP  Value for the key (errors when absent).
for k = 1:numel(d.ks)
  if dicteq(d.ks{k}, key)
    v = d.vals{k};
    return;
  end
end
error('Adytum:Dictionary:NoKey', 'The specified key is not present in this dictionary.');
end

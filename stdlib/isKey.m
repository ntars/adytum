function tf = isKey(d, key)
% ISKEY  True when the dictionary contains the key.
tf = false;
for k = 1:numel(d.ks)
  if dicteq(d.ks{k}, key)
    tf = true;
    return;
  end
end
end

function tf = isnat(t)
% ISNAT  True when a datetime value is NaT.
if isstruct(t)
  if isfield(t, 'NaT')
    nat = t.NaT;
    if iscell(nat)
      tf = false(size(nat));
      for k = 1:numel(nat)
        tf(k) = logical(nat{k});
      end
    else
      tf = logical(nat);
    end
    if numel(tf) == numel(t)
      tf = reshape(tf, size(t));
    end
    return;
  end
  tf = false;
  return;
end
tf = false;
end

function tf = isnat(t)
% ISNAT  True when a datetime value is NaT.
if isstruct(t)
  if isfield(t, 'NaT')
    tf = logical(t.NaT);
    return;
  end
  tf = false;
  return;
end
tf = false;
end

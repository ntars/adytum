function tf = dicteq(a, b)
% DICTEQ  Key equality for dictionary: text-like keys compare by text.
if ischar(a) || isstring(a)
  tf = (ischar(b) || isstring(b)) && strcmp(char(a), char(b));
else
  tf = isequal(a, b);
end
end

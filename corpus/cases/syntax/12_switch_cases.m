% switch / case / otherwise, including a cell case list.
x = 2;
switch x
  case 1
    y = 'one';
  case {2, 3}
    y = 'two-or-three';
  otherwise
    y = 'other';
end

b = shiftdim(ones(1, 3));
d = reshape(1:6, 3);
result = [size(b), size(d), size(shiftdim(ones(2, 3), 1)), size(shiftdim(ones(2, 3), -1))];

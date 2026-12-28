function B = flipdim(A, dim)
% FLIPDIM  Flip A along dimension dim (1 rows, 2 columns).
if dim == 1
    B = flipud(A);
elseif dim == 2
    B = fliplr(A);
else
    error('Adytum:InvalidArgument', 'flipdim: dim must be 1 or 2');
end
end

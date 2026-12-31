function B = padarray(A, padsize, padval, direction)
% PADARRAY  Pad an array with a constant value.
if nargin < 3 || isempty(padval), padval = 0; end
if nargin < 4 || isempty(direction), direction = 'both'; end
if numel(padsize) == 1, padsize = [padsize padsize]; end
[m, n] = size(A);
if strcmpi(direction, 'pre')
    r0 = padsize(1); c0 = padsize(2);
elseif strcmpi(direction, 'post')
    r0 = 0; c0 = 0;
else
    r0 = padsize(1); c0 = padsize(2);
end
R = m + padsize(1);
C = n + padsize(2);
if strcmpi(direction, 'both')
    R = m + 2 * padsize(1);
    C = n + 2 * padsize(2);
elseif strcmpi(direction, 'post')
    r0 = 0; c0 = 0;
elseif strcmpi(direction, 'pre')
    R = m + padsize(1);
    C = n + padsize(2);
end
B = padval * ones(R, C);
B(r0 + 1:r0 + m, c0 + 1:c0 + n) = A;
end

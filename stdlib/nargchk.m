function msg = nargchk(lo, hi, n)
% NARGCHK  Legacy argument-count check; returns an error message or ''.
if n < lo
    msg = 'Not enough input arguments.';
elseif n > hi
    msg = 'Too many input arguments.';
else
    msg = '';
end
end

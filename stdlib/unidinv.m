function x = unidinv(p, n)
% UNIDINV  Inverse discrete uniform cumulative distribution.
x = ceil(p * n);
x = min(max(x, 1), n);
end

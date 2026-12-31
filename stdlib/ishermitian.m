function tf = ishermitian(A)
% ISHERMITIAN  True when A == A' (conjugate transpose).
[ m, n ] = size(A);
if m ~= n
    tf = false;
    return;
end
if isempty(A)
    tf = true;
    return;
end
tol = 1e-12 * max(1, max(abs(A(:))));
tf = all(all(abs(A - A') <= tol));
end

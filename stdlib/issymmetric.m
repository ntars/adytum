function tf = issymmetric(A)
% ISSYMMETRIC  True when A == A.' (non-conjugate transpose).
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
tf = all(all(abs(A - A.') <= tol));
end

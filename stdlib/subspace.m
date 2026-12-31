function theta = subspace(A, B)
% SUBSPACE  Angle between column spaces of A and B.
QA = orth(A);
QB = orth(B);
if isempty(QA) || isempty(QB)
    theta = pi / 2;
    return;
end
s = svd(QA' * QB);
theta = acos(max(0, min(1, min(s))));
end

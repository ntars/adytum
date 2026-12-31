function c = rcond(A)
% RCOND  Reciprocal 1-norm condition number estimate.
if rcond_singular(A)
    c = 0;
else
    c = 1 / (norm(A, 1) * norm(inv(A), 1));
end
end

function s = rcond_singular(A)
s = abs(det(A)) < 1e-14;
end

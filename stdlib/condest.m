function c = condest(A)
% CONDEST  1-norm condition number estimate.
c = norm(A, 1) * norm(inv(A), 1);
end

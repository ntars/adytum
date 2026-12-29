function n = norminf(A)
% NORMINF  Infinity norm of a matrix (max absolute row sum).
n = max(sum(abs(A), 2));
end

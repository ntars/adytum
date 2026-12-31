function [K, P] = lqe(A, G, C, Q, R)
% LQE  Linear-quadratic estimator (Kalman filter) gain via dual CARE.
if nargin < 5 || isempty(R), R = eye(size(C, 1)); end
P = care(A', C', G * Q * G', R);
K = P * C' * inv(R);
end

function tform = fitgeotrans(moving, fixed, kind)
% FITGEOTRANS  Fit a 2-D affine transform from point correspondences.
if nargin < 3, kind = 'affine'; end
moving = double(moving);
fixed = double(fixed);
n = size(moving, 1);
if strcmpi(kind, 'translation')
    d = mean(fixed - moving, 1);
    T = eye(3);
    T(1, 3) = d(1);
    T(2, 3) = d(2);
    tform = affine2d(T);
    return;
end
if strcmpi(kind, 'similarity') || strcmpi(kind, 'rigid')
    % fit x' = a*x - b*y + tx, y' = b*x + a*y + ty
    A = zeros(2 * n, 4);
    b = zeros(2 * n, 1);
    for i = 1:n
        x = moving(i, 1); y = moving(i, 2);
        A(2*i - 1, :) = [x, -y, 1, 0];
        A(2*i, :) = [y, x, 0, 1];
        b(2*i - 1) = fixed(i, 1);
        b(2*i) = fixed(i, 2);
    end
    p = A \ b;
    T = [p(1), -p(2), p(3); p(2), p(1), p(4); 0, 0, 1];
    tform = affine2d(T);
    return;
end
% general affine
A = zeros(2 * n, 6);
b = zeros(2 * n, 1);
for i = 1:n
    x = moving(i, 1); y = moving(i, 2);
    A(2*i - 1, :) = [x, y, 1, 0, 0, 0];
    A(2*i, :) = [0, 0, 0, x, y, 1];
    b(2*i - 1) = fixed(i, 1);
    b(2*i) = fixed(i, 2);
end
p = A \ b;
T = [p(1), p(2), p(3); p(4), p(5), p(6); 0, 0, 1];
tform = affine2d(T);
end

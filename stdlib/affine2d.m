function tform = affine2d(T)
% AFFINE2D  2-D affine geometric transform descriptor (3x3 matrix).
if nargin == 0
    T = eye(3);
end
tform = struct('Type', 'affine2d', 'T', T);
end

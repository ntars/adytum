A = [1 2 3; 4 5 6; 7 8 9];
C = imcrop(A, [2 2 2 2]);
g = rgb2gray([1 0 0; 0 1 0]);
adj = imadjust([0 5 10], [0 10], [0 1]);
rz = imresize(eye(4), 0.5);
result = [C(1, 1), C(1, 2), C(2, 1), C(2, 2), g(1), g(2), adj(2), size(rz, 1), size(rz, 2)];

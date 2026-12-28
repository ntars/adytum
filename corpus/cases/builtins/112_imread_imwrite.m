A = [1 2; 3 4];
imwrite(A, '/tmp/adytum_img_112.pgm');
B = imread('/tmp/adytum_img_112.pgm');
result = B(:)';

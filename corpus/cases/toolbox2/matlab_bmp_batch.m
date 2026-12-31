X = reshape(1:12, 2, 2, 3);
imwrite(X, '/tmp/r3_rgb.bmp');
Y = imread('/tmp/r3_rgb.bmp');
ok1 = size(Y, 1) == 2 && size(Y, 2) == 2 && size(Y, 3) == 3;
ok2 = Y(1, 1, 1) == 1 && Y(2, 2, 3) == 12 && Y(2, 1, 2) == 6;
info = imfinfo('/tmp/r3_rgb.bmp');
ok3 = info.Width == 2 && info.Height == 2 && strcmp(info.ColorType, 'truecolor');
ok4 = Y(1, 2, 1) == 3 && Y(1, 2, 3) == 11;
result = double([ok1 ok2 ok3 ok4]);

% R5 S wave: image codecs, resizing/cropping, graphics handles (S42-S48).
G = uint8([0 64; 128 255]);
imwrite(G, '/tmp/r5_s42.jpg');
fid = fopen('/tmp/r5_s42.jpg', 'r');
b = fread(fid, 2, 'uint8');
fclose(fid);
ok1 = b(1) == 255 && b(2) == 216;
J = imread('/tmp/r5_s42.jpg');
ji = imfinfo('/tmp/r5_s42.jpg');
ok2 = isa(J, 'uint8') && strcmp(ji.Format, 'jpg') && isequal(size(J), [2 2]);
A = uint8(reshape(mod(1:3 * 40 * 50, 256), 40, 50, 3));
Rs = imresize(A, 0.5);
ok3 = isa(Rs, 'uint8') && isequal(size(Rs), [20 25 3]);
C = imcrop(A, [10 10 19 19]);
ok4 = isequal(size(C), [19 19 3]);
f = figure('Visible', 'off');
vals = {bar([1 2 3]), barh([1 2]), scatter([1 2], [2 4]), pie([1 2]), ...
        surf(peaks(4)), mesh(peaks(4)), contour(peaks(4)), contourf(peaks(4)), ...
        imagesc(magic(4)), pcolor(magic(4)), histogram([1 2 2 3]), ...
        histfit([1 2 3 4 5]), boxplot([1 2 3 4]), heatmap([1 2; 3 4]), ...
        plot3([1 2], [1 2], [1 2]), fill([0 1 1], [0 0 1], 'r'), ...
        patch([0 1 1], [0 0 1], 'g'), bar3(magic(3)), ...
        histogram2([1 2 2], [1 1 2])};
n = 0;
for k = 1:numel(vals)
    if numel(vals{k}) >= 1
        n = n + 1;
    end
end
ok5 = n == 19;
plot(1:3);
tv = get(gca, 'XTick');
ok6 = numel(tv) > 0;
cb = colorbar();
ok7 = numel(cb) >= 1;
close(f);
result = [ok1 ok2 ok3 ok4 ok5 ok6 ok7];

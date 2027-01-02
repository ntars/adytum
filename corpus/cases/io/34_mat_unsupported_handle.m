h = @sin;
save('/tmp/adytum_io_34.mat', 'h');
clear h;
load('/tmp/adytum_io_34.mat');
result = func2str(h);

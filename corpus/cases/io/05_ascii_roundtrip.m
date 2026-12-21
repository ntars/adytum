A = [1.5 2.5; 3.5 4.5];
save('-ascii', '/tmp/adytum_io_05.txt', 'A');
B = load('/tmp/adytum_io_05.txt');
result = B;

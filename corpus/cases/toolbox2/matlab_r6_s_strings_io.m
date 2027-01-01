% R6 S wave: strings/formatting/IO/errors/JSON (S04,S06,S07,S08,S09,S11-S13,S20,S23,S25,S27,S29-S32).
u = upper(['ab'; 'cd']);
l = lower(['AB'; 'CD']);
ok1 = isequal(size(u), [2 2]) && strcmp(u(1, :), 'AB') && isequal(size(l), [2 2]);
% S06 probe expectation vs MATLAB public semantics: char + double concatenates as char.
x = [1 'a'];
ok2 = ischar(x) && isequal(double(x), [1 97]);
d1 = datetime(2020, 1, 15, 13, 30, 0);
d2 = datetime(2020, 1, 15, 0, 0, 0);
ok3 = strcmp(datestr(d1, 'HH:MM PM'), '01:30 PM') && strcmp(datestr(d2, 'HH:MM PM'), '12:00 AM');
ok4 = strcmp(dec2bin(10, 6), '001010') && strcmp(dec2hex(10, 4), '000A') && isequal(size(dec2bin([1 2 3])), [3 2]);
dlmwrite('/tmp/r6_dlm.txt', [1 2], 'delimiter', ';');
s = fileread('/tmp/r6_dlm.txt');
ok5 = strcmp(s, sprintf('1;2\n'));
ok6 = false;
try
    error(struct('identifier', 'X:s', 'message', 'mm'));
catch e
    ok6 = strcmp(e.identifier, 'X:s') && strcmp(e.message, 'mm');
end
fid = fopen('/tmp/r6_fscanf.txt', 'w');
fprintf(fid, '1 2\n3 4\n');
fclose(fid);
fid = fopen('/tmp/r6_fscanf.txt', 'r');
A = fscanf(fid, '%d');
fclose(fid);
fid = fopen('/tmp/r6_fscanf.txt', 'r');
B = fscanf(fid, '%d', [2 2]);
fclose(fid);
ok7 = isequal(size(A), [4 1]) && isequal(B, [1 3; 2 4]);
fid = fopen('/tmp/r6_fwrite.bin', 'w');
nw = fwrite(fid, uint8([1 2 3]), 'uint8');
fclose(fid);
db = dir('/tmp/r6_fwrite.bin');
ok8 = nw == 3 && db.bytes == 3;
jb = jsondecode('[true,false]');
ok9 = islogical(jb) && numel(jb) == 2;
ok10 = strcmp(mat2str([1/3 2], 4), '[0.3333 2]') && strcmp(mat2str(int8([1 2]), 'class'), 'int8([1 2])');
ok11 = size(num2str([1 2; 3 4]), 1) == 2 && size(num2str([1; 2; 3]), 1) == 3;
[t, m] = regexp('a1b2', '(\d)', 'tokens', 'match');
ok12 = iscell(t) && iscell(t{1}) && iscell(m) && numel(m) == 2;
ok13 = isempty(sprintf('%d', [])) && isempty(sprintf('%d,', []));
ok14 = strcmp(sprintf('%x', 255), 'ff') && strcmp(sprintf('%X', 255), 'FF') && strcmp(sprintf('%o', 8), '10') && strcmp(sprintf('%*.*f', 8, 2, 3.14159), '    3.14');
ok15 = strcmp(sprintf('%s', ["a", "b"]), 'ab');
sm = string(missing);
ok16 = ismissing(sm) && strlength(sm) == 0;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16]);

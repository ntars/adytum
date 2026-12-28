filewrite('/tmp/adytum_fw_133.txt', 'abc');
s = fileread('/tmp/adytum_fw_133.txt');
[folder, name, ext] = fileparts('/x/y/z.m');
result = double([strcmp(s, 'abc'), strcmp(folder, '/x/y'), strcmp(name, 'z'), strcmp(ext, '.m')]);

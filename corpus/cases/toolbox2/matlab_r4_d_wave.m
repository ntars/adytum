% R4 D wave: D01 datetime display, D02 whos('-file') output, D03 freqz default 512.
out1 = evalc('disp(datetime(2020, 1, 15));');
ok1 = ~isempty(strfind(out1, '15-Jan-2020')) && isempty(strfind(out1, 'Year'));
out2 = evalc('disp(datetime({''2020-01-01''; ''2020-01-02''}));');
ok2 = ~isempty(strfind(out2, '01-Jan-2020')) && ~isempty(strfind(out2, '02-Jan-2020')) && isempty(strfind(out2, 'struct array'));
A = 1;
save('/tmp/r4_d_data.mat', 'A');
ZZZZ = 42;
out3 = evalc('whos(''-file'', ''/tmp/r4_d_data.mat'');');
ok3 = ~isempty(strfind(out3, 'A')) && isempty(strfind(out3, 'ZZZZ'));
[b, a] = butter(2, 0.5);
h = freqz(b, a);
ok4 = numel(h) == 512;
result = double([ok1 ok2 ok3 ok4]);

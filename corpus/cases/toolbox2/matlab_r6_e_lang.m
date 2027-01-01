% R6 E wave: language/datetime/plot/numeric APIs (E01-E07,E09-E14,E16-E21,E24,E26,E28-E32,E35,E37,E38,E40,E41).
f = figure('Visible', 'off');
plot(1:3);
p = get(gca, 'Position');
ok1 = numel(p) == 4;
close(f);
ca = addcats(categorical({'a', 'b'}), 'c', 'Before', 'a');
ok2 = numel(categories(ca)) == 3;
cm = mergecats(categorical({'a', 'b'}), {'a', 'b'});
ok3 = numel(categories(cm)) == 1;
ok4 = false;
try
    c5 = categorical({'a', 'b'});
    c5(1) = missing;
    ok4 = ismissing(c5(1));
catch
end
ok5 = false;
try
    c6 = categorical([1 2 1]);
    ok5 = numel(c6) == 3;
catch
end
ok6 = numel([{1}, {2}]) == 2 && numel([{1} {2}]) == 2;
rp = strrep({'aa'}, 'a', 'z');
ok7 = numel(strfind({'abc'}, 'b')) == 1 && strcmp(rp{1}, 'zz') && count({'aaa'}, 'a') == 3;
ok8 = false;
try
    di = datetime('2020-01-15T13:30:00');
    ok8 = hour(di) == 13;
catch
end
ok9 = false;
try
    du = datetime(2020, 1, 1, 12, 0, 0, 'TimeZone', 'UTC');
    e2 = datetime(du, 'TimeZone', 'America/New_York');
    ok9 = hour(e2) == 7;
catch
end
f = figure('Visible', 'off');
h = plot(1:3);
delete(h);
d1 = ~ishandle(h);
delete(f);
d2 = ~ishandle(f);
ok10 = d1 && d2;
dur = duration(13, 45, 30);
tod = timeofday(datetime(2020, 1, 15, 13, 30, 0));
ok11 = hour(dur) == 13 && minute(dur) == 45 && second(dur) == 30 && hour(tod) == 13;
ok12 = strcmp(char(duration(1, 2, 3)), '01:02:03');
ok13 = abs(gammainc(1, 2, 'upper') - 0.735759) < 1e-5;
Aq = uint8(reshape(mod(1:64*64, 256), 64, 64));
imwrite(Aq, '/tmp/r6_q10.jpg', 'Quality', 10);
imwrite(Aq, '/tmp/r6_q95.jpg', 'Quality', 95);
ok14 = ~strcmp(fileread('/tmp/r6_q10.jpg'), fileread('/tmp/r6_q95.jpg'));
ok15 = false;
try
    imwrite(uint8(magic(4)), '/tmp/r6_qbad.jpg', 'Quality', 999);
catch
    ok15 = true;
end
ok16 = abs(kurtosis([1 2 3 4], 0) + 1.2) < 1e-9;
ok17 = isequal(size(legendre(2, 0.5, 'norm')), [1 3]);
[Lv, Uv, pv] = lu([1 2; 3 4], 'vector');
ok18 = numel(pv) == 2 && isequal(size(pv), [2 1]);
ok19 = false;
try
    mp = containers.Map('KeyType', 'double', 'ValueType', 'any');
    mp(3) = 'x';
    ok19 = mp.Count == 1 && strcmp(mp(3), 'x');
catch
end
ok20 = numel(regexp('abc', 'a(?=b)', 'match')) == 1 && numel(regexp('aa', '(a)\1', 'match')) == 1;
ysm = smoothdata([1 2 3 4], 'movmean', 3);
ok21 = abs(ysm(2) - 2) < 1e-9;
ok22 = det(sparse([1 2; 2 4])) == 0;
spp = spline([1 2 3], [1 4 9]);
ok23 = abs(ppval(spp, 2.5) - 6.25) < 1e-9;
ok24 = false;
try
    error('X:c', 'm');
catch e
    ok24 = isfield(e.stack(1), 'column');
end
ok25 = false;
try
    sc = string(categorical({'a', 'b'}));
    ok25 = numel(sc) == 2;
catch
end
f = figure('Visible', 'off');
ax = subplot(1, 2, 1);
ok26 = numel(ax) > 0 && ishandle(ax);
tl = tiledlayout(1, 2);
axn = nexttile();
ok27 = numel(tl) > 0 && ishandle(tl) && numel(axn) > 0 && ishandle(axn);
th = title('Hi');
tg = get(gca, 'Title');
ok28 = numel(th) > 0 && ishandle(th) && isprop(tg, 'String') && strcmp(tg.String, 'Hi');
close(f);
[w1, w2] = weekday(datetime(2020, 1, 5));
ok29 = w1 == 1 && strcmp(w2, 'Sun') && strcmp(weekday(datetime(2020, 1, 5), 'short'), 'Sun');
ok30 = numel(xcorr([1 2 3])) == 5;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30]);

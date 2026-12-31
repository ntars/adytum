ok1 = abs(moment([1 2 3], 2) - 2/3) < 1e-12;
ok2 = abs(moment([1 2 3], 3)) < 1e-12;
ok3 = abs(moment([1 2 3], 4) - 2/3) < 1e-12;
ok4 = moment([1 2 3], 0) == 1;
M1 = moment([1 2; 3 4], 2);
ok5 = all(size(M1) == [1 2]) && all(abs(M1 - [1 1]) < 1e-12);
M2 = moment([1 2; 3 4], 2, 2);
ok6 = all(size(M2) == [2 1]) && all(abs(M2 - [0.25; 0.25]) < 1e-12);
[mu, s] = lognfit(exp([1 2 3]));
ok7 = abs(mu - 2) < 1e-12 && abs(s - 1) < 1e-12;
[mu0, s0] = lognfit([1 1 1]);
ok8 = mu0 == 0 && s0 == 0;
ok9 = false;
try
    lognfit([0 1 2]);
catch
    ok9 = true;
end
esc = regexptranslate('escape', 'a.b*c');
ok10 = strcmp(esc, 'a\.b\*c');
ok11 = strcmp(regexprep('a.b*c', esc, 'X'), 'X') && strcmp(regexprep('axbxc', esc, 'X'), 'axbxc');
w = regexptranslate('wildcard', 'a*b?c');
ok12 = strcmp(w, 'a.*b.c');
ok13 = strcmp(regexprep('axxbzc', w, 'X'), 'X') && strcmp(regexprep('abzc', w, 'X'), 'X') && strcmp(regexprep('axxbc', w, 'X'), 'axxbc');
w2 = regexptranslate('wildcard', 'a.b*c');
ok14 = strcmp(w2, 'a\.b.*c');
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14]);

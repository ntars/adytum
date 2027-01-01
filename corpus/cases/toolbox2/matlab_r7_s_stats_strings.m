% R7 S wave: stats, strings, format, datetime and math semantics.
% Expected values follow MATLAB public semantics (biased kurtosis/skewness,
% gamma(Inf)=Inf, missing string -> NaN, rem(x,0)=NaN, complex asin/acos,
% nthroot domain error, empty reductions NaN, xor truth table, FFF ms).
ok1 = abs(kurtosis([1 2 3 4 5]) - 1.7) < 1e-12;
ok2 = abs(kurtosis([1 2 3 4 5], 0) - 1.8) < 1e-12;
k3 = kurtosis([1 2; 3 4]);
ok3 = isequal(size(k3), [1 2]) && all(abs(k3 - [1 1]) < 1e-12);
k4 = kurtosis([1 2; 3 4], 1, 2);
ok4 = isequal(k4, [1; 1]);
ok5 = abs(kurtosis([1 2; 3 4], 1, 'all') - 1.64) < 1e-12;
ok6 = abs(skewness([1 2 3 4 10]) - 1.13841995766062) < 1e-9;
ok7 = abs(skewness([1 2 3 4 10], 0) - 1.69705627484771) < 1e-9;
ok8 = isinf(gamma(Inf)) && isinf(gamma(-2));
ok9 = ismissing(datetime('NaT')) == 1 && isnat(datetime('NaT')) == 1;
ok10 = isnan(double(string(missing))) && double("12") == 12;
ok11 = count("banana", "a") == 3 && count('banana', "a") == 3;
c = categorical({'a', missing, 'b'});
ok12 = isundefined(c(2)) && ismissing(c(2));
ok13 = isnan(rem(5, 0)) && isnan(rem(-5, 0)) && mod(5, 0) == 5;
ok14 = abs(asin(2) - (1.57079632679490 + 1.31695789692482i)) < 1e-9;
ok15 = abs(acos(2) - (-1.31695789692482i)) < 1e-9;
ok16 = false;
try
  nthroot(-16, 4);
catch
  ok16 = true;
end
ok17 = nthroot(-8, 3) == -2;
ok18 = isnan(std([])) && isnan(var([])) && isnan(median([]));
ok19 = sign(Inf) == 1 && sign(-Inf) == -1;
ok20 = isequal([xor(false,false) xor(false,true) xor(true,false) xor(true,true)], [0 1 1 0]);
ok21 = strcmp(datestr(datetime(2020,1,15,13,30,5), 'HH:MM:SS.FFF'), '13:30:05.000');
ok22 = quantile([1 2 3 4 5], 0.5, 'Method', 'exact') == 3;
ok23 = strcmp(evalc('disp([''ab'';''cd''])'), sprintf('ab\ncd\n'));
ok24 = strcmp(mat2str([1 Inf]), '[1 Inf]') && strcmp(mat2str(logical([1 0])), '[true false]') && strcmp(mat2str('abc'), '''abc''') && strcmp(mat2str(1+2i), '1+2i');
[y, mo, da, hh, mi, ss] = datevec(datetime(2020,1,15,13,30,5));
ok25 = isequal([y mo da hh mi ss], [2020 1 15 13 30 5]);
cd = caldays(5);
ok26 = days(cd) == 5 && strcmp(char(cd), '5d') && days(between(datetime(2020,1,1), datetime(2020,1,15))) == 14;
ok27 = false;
try
  assert(false, 'my:assert', 'bad value %d', 3);
catch e
  ok27 = strcmp(e.identifier, 'my:assert') && strcmp(e.message, 'bad value 3');
end
smiss = ["a", missing, "b"];
ok28 = isstring(smiss) && isequal(size(smiss), [1 3]) && ismissing(smiss(2));
ok29 = strcmp(sprintf('%+d', 5), '+5') && strcmp(sprintf('%05d', 42), '00042') && strcmp(sprintf('%.3s', 'abcdef'), 'abc') && strcmp(sprintf('%8s', 'ab'), '      ab') && strcmp(sprintf('%#x', 255), '0xff') && strcmp(sprintf('%s', 65), 'A') && strcmp(sprintf('% d', 5), ' 5');
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29]);

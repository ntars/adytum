//! Breadth-first sweep over the VM/interpreter/builtins surface: many small
//! scripts run through `eval_capture`; errors are acceptable (they exercise
//! error paths), panics are not.
const SNIPPETS: &[&str] = &[
    // arithmetic / operators
    "r = 1 + 2 * 3 - 4 / 2;",
    "r = [1 2 3] .* [4 5 6] + [1 1 1];",
    "r = [1 2; 3 4] * [5 6; 7 8];",
    "r = [1 2 3]'; r = r * [4 5 6];",
    "r = 2 .^ [1 2 3];",
    "r = [1 2; 3 4] ^ 2;",
    "r = 10 \\ 2;",
    "r = [4 6] / 2;",
    "r = [1 2; 3 4] \\ [5; 6];",
    "r = ~[1 0 2];",
    "r = [1 0 1] & [1 1 0];",
    "r = [1 0 1] | [0 0 1];",
    "r = [1 2 3] == [1 5 3];",
    "r = [1 2 3] ~= [1 5 3];",
    "r = [1 2 3] < [3 2 1];",
    "r = [1 2 3] <= [3 2 1];",
    "r = [1 2 3] > [3 2 1];",
    "r = [1 2 3] >= [3 2 1];",
    "r = 1 && 0; r = 0 || 1;",
    "r = abs(-3) + floor(2.7) + ceil(1.2) + round(2.5) + fix(-1.7);",
    "r = mod(17, 5) + rem(17, 5) + sign(-2) + gcd(12, 8) + lcm(4, 6);",
    "r = exp(0) + log(1) + log2(8) + log10(100) + sqrt(9);",
    "r = sin(0) + cos(0) + tan(0) + atan(1) + atan2(1, 1) + hypot(3, 4);",
    "r = sinh(1) + cosh(1) + tanh(0) + asin(0) + acos(1);",
    "r = erf(0) + gamma(4) + factorial(5) + nchoosek(5, 2) + primes(11);",
    "r = isprime(7) + numel(factor(12)) + nthroot(27, 3) + power(2, 3);",
    "r = bitand(7, 3) + bitor(4, 1) + bitxor(5, 1) + bitshift(1, 3);",
    "r = double(strcmp(dec2bin(5), '101')) + bin2dec('101') + hex2dec('FF');",
    // complex
    "z = 3 + 4i; r = [abs(z), real(z), imag(z), angle(z)];",
    "r = conj(1 + 2i) + complex(1, 1);",
    // arrays / indexing
    "A = magic(4); r = A(2, 3) + A(end) + A(end, 1);",
    "A = reshape(1:12, 3, 4); r = A(2:3, 1:2);",
    "A = reshape(1:12, 3, 4); r = A(:);",
    "A = reshape(1:12, 3, 4); r = sum(A, 1); r = sum(A, 2);",
    "v = [1 2 3 4]; r = v(v > 2);",
    "v = [1 2 3 4]; v(v > 2) = 0; r = v;",
    "v = [1 2 3]; v(5) = 7; r = v;",
    "v = [1 2 3 4]; v(2) = []; r = v;",
    "A = [1 2 3; 4 5 6]; A(1, :) = []; r = A;",
    "A = zeros(2, 3); A(3, 4) = 1; r = size(A);",
    "A = [1 2; 3 4]; r = A'; r = A.';",
    "r = cat(1, [1 2], [3 4]); r = cat(2, [1 2], [3 4]);",
    "r = horzcat([1 2], [3]); r = vertcat([1 2], [3 4]);",
    "r = repmat([1 2], 2, 3);",
    "r = kron([1 2], [1; 1]);",
    "r = linspace(0, 1, 5); r = 1:2:9; r = 10:-2:2;",
    "r = zeros(2, 3) + ones(2, 3) + eye(2, 3);",
    "r = diag([1 2 3]); r = tril(magic(3)); r = triu(magic(3));",
    "r = flipud([1; 2]); r = fliplr([1 2]); r = rot90([1 2; 3 4]);",
    "r = reshape(1:6, [], 2); r = numel(r);",
    "r = size(zeros(3, 4, 2)); r = ndims(zeros(3, 4, 2));",
    "r = squeeze(zeros(1, 3, 1));",
    "r = permute(zeros(2, 3, 4), [2 1 3]);",
    "r = circshift([1 2 3 4], 1);",
    "r = sort([3 1 2], 'descend'); r = sortrows([2 1; 1 2]);",
    "r = unique([3 1 2 3]); r = union([1 2], [2 3]); r = intersect([1 2], [2 3]);",
    "r = setdiff([1 2 3], [2]); r = setxor([1 2], [2 3]); r = ismember(2, [1 2]);",
    // stats
    "v = [1 2 3 4 5]; r = [mean(v), median(v), std(v), var(v), min(v), max(v), range(v)];",
    "v = [1 2 3 4 5]; r = [cumsum(v), prod(v), mode(v), iqr(v)];",
    "v = [1 NaN 3]; r = [nanmean(v), nansum(v), nanmax(v), nanstd(v)];",
    "v = [1 2 3 4]; r = movmean(v, 2); r = movsum(v, 2); r = movmax(v, 2);",
    "v = [1 2 3 4]; r = quantile(v, 0.5) + prctile(v, 50) + mad(v) + trimmean(v, 10);",
    "v = [1 2 3 100]; r = isoutlier(v); r = rmoutliers(v); r = fillmissing([1 NaN 3]);",
    "v = [1 2 3 4]; r = zscore(v); r = rescale(v); r = normalize(v);",
    "v = [1 2 3]; r = geomean(v) + harmmean(v);",
    // polynomials / interpolation
    "p = polyfit([1 2 3], [2 4 6], 1); r = polyval(p, 2); r = poly([1 2]);",
    "r = roots([1 -5 6]); r = conv([1 1], [1 1]); r = deconv([1 2 1], [1 1]);",
    "r = interp1([1 2 3], [10 20 30], 1.5); r = spline([1 2 3], [1 4 9], 1.5);",
    "r = pchip([1 2 3], [1 4 9], 1.5); r = mkpp([0 1], [1 2]); r = ppval(mkpp([0 1], [1 2]), 0.5);",
    "r = polyder([1 2 3]); r = polyint([1 2]);",
    // linear algebra
    "A = [4 2; 2 5]; r = [det(A), trace(A), rank(A), norm(A), cond(A)];",
    "A = [4 2; 2 5]; r = inv(A); r = pinv(A); r = chol(A); r = eig(A);",
    "A = [1 2; 3 4]; [q, r] = qr(A); [l, u] = lu(A); [u2, s, v] = svd(A);",
    "r = expm([0 1; 0 0]); r = sqrtm([4 0; 0 9]);",
    "A = [1 2; 3 4]; r = [dot([1 2], [3 4]), cross([1 0 0], [0 1 0])];",
    "r = norm([3 4], 1) + norm([3 4], inf) + norm([3 4], 'fro');",
    "S = sparse([1 2], [2 3], [5 7], 3, 3); r = [nnz(S), numel(full(S))];",
    "S = speye(3); r = full(S); r = issparse(S);",
    "r = accumarray([1; 1; 2], [10; 20; 5])';",
    "r = trace(magic(5)); r = cond(hilb(3)) > 1;",
    // strings
    "s = 'hello world'; r = [strlength(s), numel(strfind(s, 'o'))];",
    "r = strrep('a-b', '-', '+'); r = upper('ab'); r = lower('AB');",
    "r = strtrim('  x  '); r = strcat('a', 'b'); r = ['a' 'b'];",
    "r = strsplit('a,b,c', ','); r = strjoin({'a', 'b'}, '-');",
    "r = [contains('hello', 'ell'), startsWith('hello', 'he'), endsWith('hello', 'lo')];",
    "r = regexprep('a1b2', '[0-9]', '#'); r = numel(regexp('a1b22', '[0-9]+'));",
    "r = num2str(42); r = str2double('3.5'); r = int2str(7); r = mat2str([1 2]);",
    "r = sprintf('%d-%d', 3, 4); r = compose('%d', 5);",
    "r = pad('7', 3, '0', 'left'); r = erase('abcabc', 'b'); r = replace('abc', 'b', 'X');",
    "r = extractBefore('abcde', 'c'); r = extractAfter('abcde', 'c');",
    "r = double(strcmp('a', 'a')); r = ischar('a'); r = isstring(\"a\");",
    "r = split('a b c'); r = join({'a', 'b'}); r = isspace(' a ');",
    "r = char([97 98 99]); r = double('abc'); r = string('abc');",
    "r = dec2base(10, 2); r = base2dec('1010', 2);",
    "r = upper({'a', 'b'});",
    // cell & struct
    "c = {1, 'a', [1 2]}; r = numel(c); r = c{1}; r = class(c{2});",
    "c = {1, 2, 3}; r = cell2mat(c); r = numel(cellfun(@numel, c));",
    "c = cell(2, 2); c{1, 1} = 1; r = numel(c);",
    "s = struct('a', 1, 'b', 'x'); r = [s.a, numel(fieldnames(s)), isfield(s, 'a')];",
    "s = struct('a', 1); s.('b') = 2; r = s.b;",
    "s(1).x = 1; s(2).x = 2; r = [s(1).x, s(2).x];",
    "s = struct('a', 1); s = rmfield(s, 'a'); r = numel(fieldnames(s));",
    "s = struct('a', 1); t = setfield(s, 'b', 2); r = getfield(t, 'b');",
    "c = num2cell([1 2 3]); r = numel(c); r = cell2struct({1; 2}, {'a'; 'b'});",
    // tables & maps
    "T = table('A', [1; 2; 3], 'B', [4; 5; 6]); r = [height(T), width(T), sum(T.A)];",
    "T = table('A', [1; 2], 'B', [3; 4]); S = table2struct(T); r = S(1).A;",
    "T = table('A', [1; 2]); C = table2cell(T); r = C{2, 1};",
    "T = table('A', [1; 2]); M = table2array(T); r = size(M);",
    "m = containers.Map(); m('k') = 3; r = [m('k'), m.Count(), m.isKey('k')];",
    "m = containers.Map({'a', 'b'}, {1, 2}); r = numel(keys(m)); r = m.values(); r = m.remove('a');",
    "d = dictionary(); d('x') = 5; r = [d('x'), numel(keys(d))];",
    "d = dictionary({'a', 'b'}, {1, 2}); r = d('a'); d = remove(d, 'a'); r = numIsKey = isKey(d, 'a');",
    // datetime / duration / categorical
    "t = datetime('2026-03-15 10:20:30'); r = [t.Year, t.Month, t.Day, t.Hour];",
    "t = datetime('2026-01-31') + calmonths(1); r = [t.Month, t.Day];",
    "r = [datenum(2026, 1, 1), floor(datevec(739000)(1))];",
    "r = datestr(datenum(2026, 3, 15), 'yyyy-mm-dd');",
    "r = [year(datetime('2026-03-15')), month(datetime('2026-03-15')), day(datetime('2026-03-15'))];",
    "r = eomday(2026, 2); r = weekday(datetime('2026-03-15'));",
    "d = duration(1, 30, 0); r = [d.Seconds, seconds(d), hours(d)];",
    "c = categorical({'a', 'b', 'a'}); r = [numel(categories(c)), countcats(c)];",
    "T = timetable([1 2 3], [10; 20; 30]); r = ttsort(T); r = retime(T, [1.4 2.6]);",
    "T = timetable([1 2], [1; 2]); J = synchronize(T, timetable([1 3], [5; 6]));",
    // control flow
    "s = 0; for k = 1:10; s = s + k; end; r = s;",
    "s = 0; for k = [1 2 3]; s = s + k; end; r = s;",
    "k = 0; while k < 5; k = k + 1; end; r = k;",
    "for k = 1:10; if k > 3; break; end; end; r = k;",
    "s = 0; for k = 1:10; if k < 5; continue; end; s = s + k; end; r = s;",
    "switch 2; case 1; r = 'a'; case 2; r = 'b'; otherwise; r = 'c'; end",
    "switch 'x'; case 'a'; r = 1; otherwise; r = 0; end",
    "try; error('Adytum:InvalidArgument', 'boom'); catch e; r = e.identifier; end",
    "try; x = [1 2](5); catch e; r = e.message; end",
    "r = 0; for k = 1:3; for j = 1:2; r = r + k * j; end; end",
    // function handles / anonymous
    "f = @(x) x.^2 + 1; r = f(3);",
    "f = @sin; r = f(0); r = func2str(f); r = str2func('cos')(0);",
    "r = cellfun(@(x) x * 2, {1, 2, 3});",
    "r = arrayfun(@(x) x + 1, [1 2 3]);",
    // errors (caught by outer harness)
    "r = no_such_function_xyz(1);",
    "r = [1 2] * [1 2];",
    "A = [1 2]; r = A(5);",
    "s = struct(); r = s.nope;",
    "r = reshape(1:5, 2, 3);",
    "r = inv([1 2; 2 4]);",
    "r = chol([1 2; 2 1]);",
    "r = undefined_var_abc + 1;",
    // classdef
    "classdef P1\n properties\n x = 1\n end\n methods\n function y = getx(o)\n y = o.x;\n end\n end\nend\np = P1(); r = p.getx();",
    "classdef P2 < handle\n properties\n x = 0\n end\n methods\n function o = P2()\n o.x = 5;\n end\n end\nend\np = P2(); r = p.x;",
    "classdef P3\n methods (Static)\n function y = two()\n y = 2;\n end\n end\nend\nr = P3.two();",
];

#[test]
fn coverage_sweep_runs_without_panics() {
    for (i, src) in SNIPPETS.iter().enumerate() {
        let _ = adytum_vm::eval_capture_bounded(src, "cov", "r", 500_000);
        let _ = i;
    }
}

#[test]
fn coverage_sweep_functions_and_nargin() {
    let src = "x0 = 1; [p, q] = f(2); r = p + q;\nfunction [a, b] = f(x, y)\nif nargin < 2; y = 10; end\na = x + y; b = x * y;\nend\n";
    assert!(adytum_vm::eval_capture(src, "covf", "r").is_ok());
    let src2 = "r = g(1, 2, 3);\nfunction r = g(varargin)\nr = nargin + numel(varargin);\nend\n";
    assert!(adytum_vm::eval_capture(src2, "covg", "r").is_ok());
    let src3 = "r = fact(5);\nfunction y = fact(n)\nif n <= 1; y = 1; else; y = n * fact(n - 1); end\nend\n";
    assert!(adytum_vm::eval_capture(src3, "covr", "r").is_ok());
    let src4 = "r = nout(2);\nfunction [a, b] = nout(x)\na = x; b = x * 2;\nend\n";
    assert!(adytum_vm::eval_capture_bounded(src4, "covn", "r", 10_000).is_ok());
}

const GRAPHICS: &[&str] = &[
    "figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.png']); r = 1;",
    "figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.pdf']); r = 1;",
    "figure('Visible','off'); plot(1:5); print(gcf, [tempname() '.eps'], '-deps'); r = 1;",
    "figure('Visible','off'); plot(1:5); exportgraphics(gcf, [tempname() '.png']); r = 1;",
    "figure('Visible','off'); scatter(1:5, [2 4 1 5 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); bar([3 1 4]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); barh([3 1 4]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); hist([1 2 2 3 3 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); histogram([1 2 2 3]); saveas(gcf, [tempname() '.png']); r = 1;",
    "figure('Visible','off'); plot3(1:5, 1:5, (1:5).^2); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); surf(magic(4)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); mesh(magic(4)); saveas(gcf, [tempname() '.png']); r = 1;",
    "figure('Visible','off'); contour(magic(4)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); contourf(magic(4)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); contour3(magic(3)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); imagesc(magic(4)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); stem(1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); stairs(1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); area(1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); errorbar(1:5, [1 2 1 2 1]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); loglog(1:5, 1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); semilogx(1:5, 1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); semilogy(1:5, 1:5); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); pie([1 2 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); pie3([1 2 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); polarplot(0:0.5:3, 1:7); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); compass([1 2 3], [3 2 1]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); feather([1 2 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); quiver(1:3, 1:3, [1 1 1], [1 1 1]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); scatter3(1:3, 1:3, 1:3); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); bar3([1 2 3]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); stem3(1:3, 1:3, 1:3); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); boxplot([1 2 3 4 5]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); histogram2([1 2 2 3], [1 1 2 2]); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); waterfall(magic(4)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); ribbon(magic(3)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); slice(magic(3)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); surf(peaks(10)); saveas(gcf, [tempname() '.svg']); r = 1;",
    "x = 1:10; figure('Visible','off'); plot(x, x.^2); title('t'); xlabel('x'); ylabel('y'); legend('a'); grid on; box on; hold on; plot(x, x); hold off; saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); subplot(1, 2, 1); plot(1:3); subplot(1, 2, 2); bar(1:3); sgtitle('s'); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); plot(1:5); axis([0 6 0 6]); xlim([0 6]); ylim([0 6]); colormap('parula'); colorbar; saveas(gcf, [tempname() '.png']); r = 1;",
    "f = figure('Visible','off'); r = ishandle(f); clf; close(gcf); close all; drawnow; r = 1;",
    "figure; plot(1:3); r = gcf() > 0; close all; r = 1;",
    "figure('Visible','off'); plot(1:5, 'r--'); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); loglog(1:5, 1:5); saveas(gcf, [tempname() '.pdf']); r = 1;",
    "figure('Visible','off'); semilogy(1:5, 1:5); saveas(gcf, [tempname() '.eps']); r = 1;",
    "figure('Visible','off'); plot(1:5); r = gca() ~= 0; saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); z = peaks(5); surf(z); zlabel('z'); saveas(gcf, [tempname() '.svg']); r = 1;",
    "figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.jpg']); r = 1;",
];

#[test]
fn coverage_sweep_graphics() {
    for src in GRAPHICS {
        let _ = adytum_vm::eval_capture_bounded(src, "covg", "r", 500_000);
    }
}

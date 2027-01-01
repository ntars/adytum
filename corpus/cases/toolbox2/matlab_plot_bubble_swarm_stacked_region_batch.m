% bubblechart/swarmchart/stackedplot/xregion (analytic).
close all;
h1 = bubblechart([1 2 3], [4 5 6], [10 20 30]);
ok1 = strcmp(h1.Type, 'bubblechart') && max(abs(h1.XData - [1 2 3])) == 0 && max(abs(h1.YData - [4 5 6])) == 0;
ok2 = max(abs(h1.SizeData - [10 20 30])) == 0 && isempty(h1.CData) && h1.Figure == 1;
h2 = bubblechart([1 2], [3 4], 5);
ok3 = max(abs(h2.SizeData - [5 5])) == 0;
h3 = bubblechart([1 2], [3 4], [1 2], [10 20]);
ok4 = max(abs(h3.CData - [10 20])) == 0;
h4 = bubblechart([1 2], [3 4], [1 2], [1 0 0; 0 1 0]);
ok5 = isequal(size(h4.CData), [2 3]) && h4.CData(1, 1) == 1 && h4.CData(2, 2) == 1;
h5 = bubblechart([1 2], [3 4], [1 2], 'r');
ok6 = strcmp(h5.CData, 'r');
h6 = bubblechart(1:4, 1:4, 1:4, [1 0 0]);
ok7 = max(abs(h6.CData - [1 0 0])) == 0;
figure(1);
saveas(gcf, '/tmp/adytum_bubble_case.png');
ok8 = exist('/tmp/adytum_bubble_case.png', 'file') > 0;
ok9 = false;
try
  bubblechart([1 2], [3], 1);
catch
  ok9 = true;
end
ok10 = false;
try
  bubblechart([1 2], [3 4], [-1 2]);
catch
  ok10 = true;
end
ok11 = false;
try
  bubblechart([1 NaN], [3 4], [1 2]);
catch
  ok11 = true;
end
ok12 = false;
try
  bubblechart([], [], 1);
catch
  ok12 = true;
end
ok13 = false;
try
  bubblechart([1 2], [3 4], [1 2], [1 2 3 4]);
catch
  ok13 = true;
end
ok14 = false;
try
  bubblechart('a', 'b', 1);
catch
  ok14 = true;
end
ok15 = false;
try
  bubblechart([1 2], [3 4]);
catch
  ok15 = true;
end
close all;

hs = swarmchart([1 1 1 2 2], [0 0 0 1 1]);
ok16 = strcmp(hs.Type, 'swarmchart') && max(abs(hs.Offsets - [-0.1 0 0.1 -0.05 0.05])) < 1e-12;
ok17 = max(abs(hs.XData - [0.9 1 1.1 1.95 2.05])) < 1e-12 && max(abs(hs.OriginalX - [1 1 1 2 2])) == 0;
ok18 = max(abs(hs.YData - [0 0 0 1 1])) == 0 && hs.Width == 0.1 && max(abs(hs.SizeData - 6 * ones(1, 5))) == 0;
hs2 = swarmchart([1 1 1], [2 2 2], 'Width', 0.2);
ok19 = max(abs(hs2.Offsets - [-0.2 0 0.2])) < 1e-12 && hs2.Width == 0.2;
hs3 = swarmchart([1 1 2], [1 2 5]);
ok20 = max(abs(hs3.Offsets)) == 0;
hs4 = swarmchart([1 1], [1 1], 10, [1 2]);
ok21 = max(abs(hs4.SizeData - [10 10])) == 0 && max(abs(hs4.CData - [1 2])) == 0;
hs5 = swarmchart([1 1], [1 1], [3 4], 'b');
ok22 = max(abs(hs5.SizeData - [3 4])) == 0 && strcmp(hs5.CData, 'b');
figure(1);
saveas(gcf, '/tmp/adytum_swarm_case.png');
ok23 = exist('/tmp/adytum_swarm_case.png', 'file') > 0;
ok24 = false;
try
  swarmchart([1 2], [1]);
catch
  ok24 = true;
end
ok25 = false;
try
  swarmchart([1 2], [1 2], 'Width', -1);
catch
  ok25 = true;
end
ok26 = false;
try
  swarmchart([1 2], [1 2], 'Width', 0);
catch
  ok26 = true;
end
ok27 = false;
try
  swarmchart([1 2], [1 2], 'Bogus', 1);
catch
  ok27 = true;
end
ok28 = false;
try
  swarmchart([1 2], [1 2], 'Width');
catch
  ok28 = true;
end
ok29 = false;
try
  swarmchart([1 2], [1 NaN]);
catch
  ok29 = true;
end
ok30 = false;
try
  swarmchart([1 2], [1 2], [1 2 3]);
catch
  ok30 = true;
end
close all;

H = stackedplot([1 10; 2 20; 3 30]);
ok31 = strcmp(H.Type, 'stackedplot') && max(abs(H.XData - [1; 2; 3])) == 0 && max(max(abs(H.YData - [1 10; 2 20; 3 30]))) == 0;
ok32 = H.NumAxes == 2 && strcmp(H.Labels{1}, 'Y1') && strcmp(H.Labels{2}, 'Y2');
x = [0; 1; 2];
y1 = [1; 4; 9];
y2 = [2; 5; 10];
H2 = stackedplot(x, y1, y2, 'Labels', {'a', 'b'}, 'Title', 'T');
ok33 = max(abs(H2.XData - x)) == 0 && max(max(abs(H2.YData - [y1 y2]))) == 0 && H2.NumAxes == 2;
ok34 = strcmp(H2.Labels{1}, 'a') && strcmp(H2.Labels{2}, 'b') && strcmp(H2.Title, 'T');
H3 = stackedplot(x, [y1 y2]);
ok35 = max(max(abs(H3.YData - H2.YData))) == 0 && max(abs(H3.XData - x)) == 0;
H4 = stackedplot({y1, y2});
ok36 = max(max(abs(H4.YData - H2.YData))) == 0 && max(abs(H4.XData - [1; 2; 3])) == 0;
T1 = timetable([1; 2], [10; 20], 'VariableNames', {'A'});
H5 = stackedplot(T1);
ok37 = max(abs(H5.XData - [1; 2])) == 0 && max(abs(H5.YData - [10; 20])) == 0 && strcmp(H5.Labels{1}, 'A');
T2 = timetable([1; 2], [10; 20], [30; 40], 'VariableNames', {'A', 'B'});
H6 = stackedplot(T2);
ok38 = max(max(abs(H6.YData - [10 30; 20 40]))) == 0 && strcmp(H6.Labels{1}, 'A') && strcmp(H6.Labels{2}, 'B');
Tb = array2table([1 2; 3 4], 'VariableNames', {'P', 'Q'});
H7 = stackedplot(Tb);
ok39 = max(max(abs(H7.YData - [1 2; 3 4]))) == 0 && strcmp(H7.Labels{1}, 'P') && strcmp(H7.Labels{2}, 'Q');
figure(1);
saveas(gcf, '/tmp/adytum_stacked_case.png');
ok40 = exist('/tmp/adytum_stacked_case.png', 'file') > 0;
ok41 = false;
try
  stackedplot();
catch
  ok41 = true;
end
ok42 = false;
try
  stackedplot(x, y1(1:2));
catch
  ok42 = true;
end
ok43 = false;
try
  stackedplot(y1, 'Labels', {'a', 'b'});
catch
  ok43 = true;
end
ok44 = false;
try
  stackedplot(y1, 'Bogus', 1);
catch
  ok44 = true;
end
ok45 = false;
try
  stackedplot(y1, 'Title');
catch
  ok45 = true;
end
ok46 = false;
try
  stackedplot({y1, y1(1:2)});
catch
  ok46 = true;
end
ok47 = false;
try
  stackedplot('abc');
catch
  ok47 = true;
end
close all;

figure(1);
plot(1:5, 2:6);
hx = xregion(2, 4);
ok48 = strcmp(hx.Type, 'constantregion') && max(abs(hx.Value - [2 4])) == 0 && max(abs(hx.YLimits - [2 6])) == 0;
ok49 = max(abs(hx.FaceColor - [0.8 0.8 0.8])) < 1e-12 && hx.FaceAlpha == 1;
ch = get(gca, 'Children');
ok50 = strcmp(ch.Type, 'line');
hx2 = xregion([1 3], 'FaceColor', 'r', 'FaceAlpha', 0.5);
ok51 = max(abs(hx2.Value - [1 3])) == 0 && strcmp(hx2.FaceColor, 'r') && hx2.FaceAlpha == 0.5;
hx3 = xregion(1, 2, 'FaceColor', [0 0 1]);
ok52 = max(abs(hx3.FaceColor - [0 0 1])) == 0;
figure(2);
hx4 = xregion([1 2]);
ok53 = max(abs(hx4.YLimits - [0 1])) == 0;
saveas(gcf, '/tmp/adytum_xregion_case.png');
ok54 = exist('/tmp/adytum_xregion_case.png', 'file') > 0;
ok55 = false;
try
  xregion();
catch
  ok55 = true;
end
ok56 = false;
try
  xregion(1);
catch
  ok56 = true;
end
ok57 = false;
try
  xregion(2, 2);
catch
  ok57 = true;
end
ok58 = false;
try
  xregion([3 1]);
catch
  ok58 = true;
end
ok59 = false;
try
  xregion(NaN, 2);
catch
  ok59 = true;
end
ok60 = false;
try
  xregion(1, 2, 'FaceColor', [2 0 0]);
catch
  ok60 = true;
end
ok61 = false;
try
  xregion(1, 2, 'FaceAlpha', 1.5);
catch
  ok61 = true;
end
ok62 = false;
try
  xregion(1, 2, 'Bogus', 1);
catch
  ok62 = true;
end
ok63 = false;
try
  xregion(1, 2, 'FaceColor');
catch
  ok63 = true;
end
ok64 = false;
try
  xregion('a', 'b');
catch
  ok64 = true;
end
close all;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ...
  ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ...
  ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39 ok40 ok41 ok42 ok43 ok44 ok45 ok46 ok47 ...
  ok48 ok49 ok50 ok51 ok52 ok53 ok54 ok55 ok56 ok57 ok58 ok59 ok60 ok61 ok62 ok63 ok64]);

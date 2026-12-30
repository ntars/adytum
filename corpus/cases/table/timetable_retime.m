T = timetable([3 1 2], [10; 20; 30]);
Ts = ttsort(T);
R = retime(Ts, [1.5 2.5]);
J = synchronize(timetable([1 2 3], [10; 20; 30]), timetable([2 3 4], [200; 300; 400]));
result = [Ts.Time, R.Time, R.Data', J.Time, J.DataA', J.DataB'];

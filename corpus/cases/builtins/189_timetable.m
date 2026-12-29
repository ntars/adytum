T = timetable([3 1 2], [30; 10; 20]);
T = ttsort(T);
R = retime(T, [1.4 2.6]);
J = synchronize(T, timetable([1 2 4], [7 8 9]));
result = [T.Time, T.Data', R.Data', J.Time, J.DataA', J.DataB'];

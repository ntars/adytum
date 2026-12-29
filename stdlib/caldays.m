function cd = caldays(n)
% CALDAYS  Calendar duration of n days (add to a datetime with +).
cd = struct('CalendarDuration', 1, 'Months', 0, 'Days', n);
end

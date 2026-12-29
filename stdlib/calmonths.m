function cd = calmonths(n)
% CALMONTHS  Calendar duration of n months (add to a datetime with +).
cd = struct('CalendarDuration', 1, 'Months', n, 'Days', 0);
end

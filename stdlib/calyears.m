function cd = calyears(n)
% CALYEARS  Calendar duration of n years (add to a datetime with +).
cd = struct('CalendarDuration', 1, 'Months', 12 * n, 'Days', 0);
end

function cd = calyears(n)
% CALYEARS  Calendar duration of n years (vector-aware).
sz = size(n);
cd = struct('CalendarDuration', num2cell(ones(sz)), 'Months', num2cell(12 * n), ...
            'Days', num2cell(zeros(sz)), 'Milliseconds', num2cell(zeros(sz)));
end

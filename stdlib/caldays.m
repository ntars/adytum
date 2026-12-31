function cd = caldays(n)
% CALDAYS  Calendar duration of n days (vector-aware).
sz = size(n);
cd = struct('CalendarDuration', num2cell(ones(sz)), 'Months', num2cell(zeros(sz)), ...
            'Days', num2cell(n), 'Milliseconds', num2cell(zeros(sz)));
end

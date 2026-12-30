function b = between(d1, d2)
% BETWEEN  Calendar duration between two datetimes.
%   b = between(d1, d2) returns a calendarDuration struct with Months,
%   Days and Milliseconds fields (MATLAB-style). d1, d2 may be char.
%   d1 and d2 must be scalar datetimes (vectorization is not supported).
    if ischar(d1), d1 = datetime(d1); end
    if ischar(d2), d2 = datetime(d2); end
    if ~isstruct(d1) || ~isstruct(d2)
        error('Adytum:InvalidArgument', 'between: arguments must be datetime structs');
    end
    % components
    y1 = d1.Year; m1 = d1.Month; d1day = d1.Day;
    h1 = d1.Hour; mi1 = d1.Minute; s1 = d1.Second;
    y2 = d2.Year; m2 = d2.Month; d2day = d2.Day;
    h2 = d2.Hour; mi2 = d2.Minute; s2 = d2.Second;
    % integer months from d1 to d2 (without exceeding d2)
    total_months = (y2 - y1) * 12 + (m2 - m1);
    % try from high to low
    m = total_months;
    while m > 0
        if calmonth_le(d1, m, d2)
            break;
        end
        m = m - 1;
    end
    while m < 0
        if calmonth_le(d2, -m, d1)
            break;
        end
        m = m + 1;
    end
    % apply m months to d1 (end-of-month clamp)
    [y, mo] = add_months(y1, m1, m);
    day = min(d1day, days_in_month(y, mo));
    % serial difference in days + ms for the remainder
    s1ser = serial_from(y, mo, day, h1, mi1, s1);
    s2ser = serial_from(y2, m2, d2day, h2, mi2, s2);
    rem_days = floor(s2ser - s1ser);
    rem_ms = round((s2ser - s1ser - rem_days) * 86400000);
    if rem_ms < 0
        rem_ms = rem_ms + 86400000;
        rem_days = rem_days - 1;
    end
    if rem_ms >= 86400000
        rem_ms = rem_ms - 86400000;
        rem_days = rem_days + 1;
    end
    % sign handling when d2 < d1
    if serial_from(y1, m1, d1day, h1, mi1, s1) > serial_from(y2, m2, d2day, h2, mi2, s2)
        m = -m;
        rem_days = -rem_days;
        rem_ms = -rem_ms;
    end
    b = struct('CalendarDuration', 1, 'Months', m, 'Days', rem_days, 'Milliseconds', rem_ms);
end

function tf = calmonth_le(d1, m, d2)
    y1 = d1.Year; mo1 = d1.Month; day1 = d1.Day;
    [y, mo] = add_months(y1, mo1, m);
    day = min(day1, days_in_month(y, mo));
    ser = serial_from(y, mo, day, d1.Hour, d1.Minute, d1.Second);
    tf = ser <= serial_from(d2.Year, d2.Month, d2.Day, d2.Hour, d2.Minute, d2.Second);
end

function [y, mo] = add_months(y0, m0, delta)
    total = (y0 * 12 + (m0 - 1)) + delta;
    y = floor(total / 12);
    mo = mod(total, 12) + 1;
    if mo < 1
        mo = mo + 12;
        y = y - 1;
    end
end

function n = days_in_month(y, m)
    if m == 2
        leap = (mod(y, 4) == 0 && (mod(y, 100) ~= 0 || mod(y, 400) == 0));
        if leap
            n = 29;
        else
            n = 28;
        end
    elseif m == 4 || m == 6 || m == 9 || m == 11
        n = 30;
    else
        n = 31;
    end
end

function s = serial_from(y, mo, d, h, mi, sec)
    % days since 1970-01-01 (MATLAB serial date number style, days)
    % Use a simple civil-date serial: days from 0001-01-01 then subtract offset.
    a = floor((14 - mo) / 12);
    yy = y + 4800 - a;
    mm = mo + 12 * a - 3;
    jd = d + floor((153 * mm + 2) / 5) + 365 * yy + floor(yy / 4) - floor(yy / 100) + floor(yy / 400) - 32045;
    s = jd - 719163 + (h * 3600 + mi * 60 + sec) / 86400;
end

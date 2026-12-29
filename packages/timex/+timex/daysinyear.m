function n = daysinyear(y)
% DAYSINYEAR  Number of days in year y.
if (mod(y, 4) == 0 && mod(y, 100) ~= 0) || mod(y, 400) == 0
  n = 366;
else
  n = 365;
end
end

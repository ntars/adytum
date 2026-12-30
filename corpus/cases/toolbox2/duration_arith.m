d = days(10);
a = [double(strcmp(class(d), 'duration')), d.Seconds, hours(2).Minutes, (days(1)+hours(12)).Days, (days(2)-hours(6)).Hours, days(1)/hours(2), (-days(1)).Seconds, double(days(1)==hours(24)), duration('01:02:03').Seconds];
result = a;

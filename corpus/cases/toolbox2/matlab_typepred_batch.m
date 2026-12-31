c = categorical({'a', 'b'});
ok1 = iscategory(c) && ~iscategory(1);
o = ordinal({'low'}, {'low'});
ok2 = isordinal(o) && ~isordinal(c);
cd = calendarDuration(0, 1, 0);
ok3 = iscalendarDuration(cd) && ~iscalendarDuration(c);
ok4 = ~isordinal(calendarDuration(0, 1, 0));
result = double([ok1 ok2 ok3 ok4]);

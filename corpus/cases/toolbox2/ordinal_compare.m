o1 = ordinal({'low'}, {'low', 'mid', 'high'});
o2 = ordinal({'high'}, {'low', 'mid', 'high'});
om = ordinal({'mid'}, {'low', 'mid', 'high'});
result = [double(o1 < om), double(o1 < o2), double(o2 > om), double(om >= o1), double(o1 > om), double(o2 <= om)];

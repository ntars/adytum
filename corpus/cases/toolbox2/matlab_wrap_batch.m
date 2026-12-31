ok1 = wrapTo180(190) == -170 && wrapTo180(-180) == -180;
ok2 = wrapTo180(180) == -180;
ok3 = wrapTo360(-90) == 270 && wrapTo360(360) == 0;
result = double([ok1 ok2 ok3]);

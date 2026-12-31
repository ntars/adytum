ok1 = lognrnd(0, 1) > 0 && isfinite(lognrnd(0, 1));
ok2 = wblrnd(1, 2) > 0 && isfinite(wblrnd(1, 2));
ok3 = raylrnd(1) > 0 && isfinite(raylrnd(1));
ok4 = wblrnd(2, 3) > 0 && raylrnd(2) > 0;
result = double([ok1 ok2 ok3 ok4]);

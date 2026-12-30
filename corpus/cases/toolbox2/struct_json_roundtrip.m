S.a = 1; S.b = 'hi'; S.c = [1 2 3];
writestruct(S, '/tmp/adytum_rs_rt.json');
T = readstruct('/tmp/adytum_rs_rt.json');
result = [T.a, double(strcmp(T.b, 'hi')), T.c(1), T.c(2), T.c(3)];

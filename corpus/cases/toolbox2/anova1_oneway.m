[p, tbl, stats] = anova1([1 2 3 4 5 6], [1 1 2 2 3 3]);
[p2, tbl2] = anova1([1 2; 3 4; 5 6]);
result = [tbl{2,5}, round(p*1e9)/1e9, tbl2{2,5}, round(p2*1e9)/1e9, double(stats.df == 3), anova1([1 2 3])];

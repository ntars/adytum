[p, tbl] = anova2([1 2; 3 5; 4 6]);
result = [round(p(1)*1e9)/1e9, round(p(2)*1e9)/1e9, round(tbl{3,5}*1e6)/1e6, round(tbl{2,5}*1e6)/1e6];

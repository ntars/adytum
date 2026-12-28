[h, p] = ttest([1 2 3 4 5]);
result = [tcdf(1, 1), tcdf(0, 5), betainc(0.5, 2, 3), gammaln(5), h, p];

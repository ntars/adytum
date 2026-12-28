s = 0;
parfor i = 1:100:500
  s = s + i;
end
result = [s, maxNumCompThreads()];

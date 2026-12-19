% for and parfor loops.
s = 0;
for k = 1:10
  s = s + k;
end
for i = [1 2; 3 4]
  s = s + i;
end
parfor j = 1:3
  s = s + j;
end

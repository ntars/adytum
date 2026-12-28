function n = count(str, pat)
% COUNT  Number of occurrences of pat inside str.
idx = strfind(str, pat);
n = numel(idx);
end

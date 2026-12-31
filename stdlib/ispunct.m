function tf = ispunct(c)
% ISPUNCT  True for punctuation characters.
d = double(c);
tf = (d >= 33 & d <= 47) | (d >= 58 & d <= 64) | (d >= 91 & d <= 96) | (d >= 123 & d <= 126);
end

function tf = isalpha(c)
% ISALPHA  True for alphabetic characters.
d = double(c);
tf = (d >= 65 & d <= 90) | (d >= 97 & d <= 122);
end

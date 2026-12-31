function tf = isalnum(c)
% ISALNUM  True for alphabetic or numeric characters.
d = double(c);
tf = (d >= 65 & d <= 90) | (d >= 97 & d <= 122) | (d >= 48 & d <= 57);
end

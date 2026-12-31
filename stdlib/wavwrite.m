function wavwrite(y, fs, filename)
% WAVWRITE  Legacy alias for audiowrite.
if ischar(fs) || isstring(fs)
    filename = char(fs);
    fs = 8000;
end
audiowrite(char(filename), y, fs);
end

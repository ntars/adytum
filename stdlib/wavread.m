function [y, fs] = wavread(filename)
% WAVREAD  Legacy alias for audioread.
[y, fs] = audioread(filename);
end

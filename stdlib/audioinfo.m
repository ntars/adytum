function info = audioinfo(filename)
% AUDIOINFO  Basic audio file metadata.
[y, fs] = audioread(filename);
info = struct('Filename', filename, 'SampleRate', fs, 'TotalSamples', size(y, 1), ...
    'Duration', size(y, 1) / fs, 'NumChannels', size(y, 2));
end

fs = 8000; t = (0:499)' / fs;
y = [0.5 * sin(2 * pi * 440 * t), 0.25 * cos(2 * pi * 440 * t)];
audiowrite('/tmp/adytum_wav_st.wav', y, fs, 'BitsPerSample', 16);
[z, fz] = audioread('/tmp/adytum_wav_st.wav');
result = [size(z, 1), size(z, 2), double(max(abs(z(:, 1) - y(:, 1))) <= 1 / 32768), double(max(abs(z(:, 2) - y(:, 2))) <= 1 / 32768)];

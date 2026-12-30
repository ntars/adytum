fs = 8000; t = (0:999)' / fs; y = 0.5 * sin(2 * pi * 440 * t);
audiowrite('/tmp/adytum_wav_rt.wav', y, fs);
[z, fz] = audioread('/tmp/adytum_wav_rt.wav');
result = [size(z, 1), size(z, 2), fz, double(max(abs(z - y)) <= 1 / 32768)];

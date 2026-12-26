function y = sawtooth(t)
% SAWTOOTH  Sawtooth wave with period 2*pi, range [-1, 1) and y(0) = 0.
    y = 2 * (t/(2*pi) - floor(t/(2*pi) + 0.5));
end

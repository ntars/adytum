function r = betarnd(a, b)
% BETARND  Beta random numbers via gamma ratio.
x = gamrnd(a, 1);
y = gamrnd(b, 1);
r = x / (x + y);
end

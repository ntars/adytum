% Numerical iteration: Newton-style square root and Babylonian loop.
x = 10;
guess = x / 2;
for k = 1:30
  guess = (guess + x / guess) / 2;
end
result = round(guess * 1e10) / 1e10;

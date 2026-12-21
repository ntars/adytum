result = round(fminbnd(@(x) (x-2).^2, 0, 5) * 1e6) / 1e6;

function r = normrnd(mu, sigma)
% NORMRND  Normal random values with mean mu and standard deviation sigma.
r = mu + sigma .* randn(size(mu));
end

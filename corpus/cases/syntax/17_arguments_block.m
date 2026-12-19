function r = scaled(x, opts)
arguments
  x double
  opts.Scale double = 1
end
r = x * opts.Scale;
end

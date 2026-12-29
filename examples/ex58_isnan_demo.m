x = [1 NaN Inf -Inf 2];
result = double([isnan(x(2)), isinf(x(3)), isfinite(x(1))]);

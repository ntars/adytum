function stats = graycoprops(glcm, propnames)
% GRAYCOPROPS  Properties of a gray-level co-occurrence matrix.
% stats = graycoprops(glcm) returns a struct with Contrast, Correlation,
% Energy, and Homogeneity. A char or cellstr second argument selects
% properties; each is evaluated on the normalized GLCM.
G = double(glcm);
if ndims(G) > 2
    error('Adytum:InvalidArgument', 'graycoprops: expected a 2-D GLCM');
end
[m, n] = size(G);
total = sum(G(:));
if total == 0
    P = G;
else
    P = G / total;
end
if nargin < 2 || isempty(propnames)
    props = {'Contrast', 'Correlation', 'Energy', 'Homogeneity'};
elseif ischar(propnames)
    props = {propnames};
elseif iscell(propnames)
    props = propnames;
else
    error('Adytum:InvalidArgument', 'graycoprops: properties must be char or cellstr');
end
contrast = 0;
energy = 0;
homog = 0;
mu_i = 0; mu_j = 0;
for i = 1:m
    for j = 1:n
        p = P(i, j);
        contrast = contrast + (i - j)^2 * p;
        energy = energy + p^2;
        homog = homog + p / (1 + abs(i - j));
        mu_i = mu_i + i * p;
        mu_j = mu_j + j * p;
    end
end
si2 = 0; sj2 = 0; cov = 0;
for i = 1:m
    for j = 1:n
        p = P(i, j);
        si2 = si2 + (i - mu_i)^2 * p;
        sj2 = sj2 + (j - mu_j)^2 * p;
        cov = cov + (i - mu_i) * (j - mu_j) * p;
    end
end
si = sqrt(si2);
sj = sqrt(sj2);
if si == 0 || sj == 0
    corr = NaN;
else
    corr = cov / (si * sj);
end
stats = struct();
for k = 1:numel(props)
    name = props{k};
    key = lower(name);
    if strcmp(key, 'contrast')
        stats.Contrast = contrast;
    elseif strcmp(key, 'correlation')
        stats.Correlation = corr;
    elseif strcmp(key, 'energy')
        stats.Energy = energy;
    elseif strcmp(key, 'homogeneity')
        stats.Homogeneity = homog;
    else
        error('Adytum:InvalidArgument', 'graycoprops: unknown property');
    end
end
end

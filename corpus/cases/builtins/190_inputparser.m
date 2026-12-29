p = inputParser();
p.addRequired('x');
p.addOptional('n', 7);
p.addParameter('scale', 1);
p.parse(5);
q = inputParser();
q.addParameter('k', 2);
q.parse('k', 9);
result = [p.Results.x, p.Results.n, p.Results.scale, numel(p.UsingDefaults), q.Results.k, numel(q.UsingDefaults)];

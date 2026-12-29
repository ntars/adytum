C = {1, 2, 3}; v = cell2mat(C); result = [numel(C), sum(v), numel(cellfun(@numel, C))];
